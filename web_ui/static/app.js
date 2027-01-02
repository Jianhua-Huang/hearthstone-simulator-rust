'use strict';
const $=id=>document.getElementById(id);
const artwork=Object.create(null);
const types={play_card:'出牌',attack:'攻击',use_hero_power:'英雄技能',end_turn:'结束回合',concede:'认输',select_choice:'提交选择',use_hand_action:'手牌主动操作',use_location:'使用地标',use_minion_ability:'随从能力',launch_starship:'发射星舰',use_interactable:'交互物'};
const errors={invalid_action:'操作不合法，请按当前合法操作重新选择。',stale_observation:'局面已变化，旧操作已拒绝；请根据刷新后的局面重选。',unsupported_rule:'此来源的规则尚未支持玩家接口。',unsupported_target_domain:'此目标范围尚未支持玩家接口。',enumeration_limit:'选择组合超出枚举预算，请使用上方选择面板。',rule_error:'引擎无法枚举此局面的完整操作。',resolution_failed:'引擎结算失败，本次操作已回滚。',seat_session_required:'原对局会话已失效，请点击创建新局。',host_error:'本地服务处理失败，请查看服务与演示配置。',origin_rejected:'请使用 127.0.0.1 的本地页面。'};
let resetArmed=false, concedeArmed=false, selected=null;
let previewTimer=null;
let tabletopDrag=null, dragClickUntil=0, dragClickRef=null;
let releasedCardPose=null, presentationEpoch=0;
let cardCatalog=null;
let cardCatalogRequest=null,assemblyMetadataMessage=null;
let assemblySelection=null;
let choiceSelection=null,choiceMetadataMessage=null;
const cardCatalogById=new Map();
const cardKindNames={minion:'随从',spell:'法术',weapon:'武器',location:'地标',hero:'英雄',hero_power:'英雄技能',enchantment:'附魔'};
const handReasons={game_not_playing:'对局已结束，请创建新局。',opening_pending:'完成双方换牌后可加牌。',choice_pending:'请先完成当前选择。',not_your_turn:'自己的回合才能加牌。',handoff_pending:'请先完成座位交接。',hand_full:'手牌已满，请先打出一些牌。',choice_only:'此项是选择专用定义，不能直接加入手牌。',card_not_hand_playable:'此类型不能直接加入手牌。',unknown_card:'当前模拟器尚未接入这张牌。'};
handReasons.special_card_template='此项需要专用场景生成，不能直接加入手牌。';
Object.assign(errors,{unknown_card:handReasons.unknown_card,card_not_hand_playable:handReasons.card_not_hand_playable,choice_only:handReasons.choice_only,hand_full:handReasons.hand_full,special_card_template:handReasons.special_card_template});
errors.test_hand_adjustment_unavailable='当前局面无法加入卡牌，原局面已保留。';
let botTimer=null, botGeneration=0, botPaused=false, pauseAfterWork=false, botClientError='';
const runningAnimations=new Set();
let token=sessionStorage.getItem('hs-seat')||'', message=null, busy=false;
const manaReasons={game_not_playing:'对局已结束，请创建新局。',opening_pending:'完成换牌后可调整法力。',choice_pending:'完成当前选择后可调整法力。',not_your_turn:'交接到当前回合的玩家后可调整法力。',special_mana_active:'当前有过载或临时法力，结清后可调整。'};
Object.assign(errors,{invalid_mana:'请输入 0–10 之间的整数。',mana_above_cap:'不能超过当前对局的法力上限。',test_adjustment_unavailable:'当前局面无法调整法力，原局面已保留。',...manaReasons,handoff_pending:'请先完成座位交接。'});
Object.assign(errors,{stale_opponent_step:'托管状态已更新，请按最新局面重试。',invalid_opponent:'请选择电脑托管或双人手动。',opponent_controls_seat:'请先暂停托管，再交接座位。',opponent_disabled:'对手托管已关闭。',opponent_paused:'对手托管已暂停。',opponent_not_acting:'当前不需要对手操作。',enumeration_failed:'当前规则无法完整列出操作，可切换手动查看。',choice_unavailable:'当前选择无法自动完成，可切换手动查看。',action_budget_exhausted:'本轮自动操作达到上限，可重试或手动接管。',command_rejected:'操作未被接受，可刷新后重试。',opponent_failed:'操作结算失败，可重试或手动接管。',no_legal_actions:'当前没有可继续的合法操作。'});
function notice(s){$('error').textContent=s||'';}
// Bounded per-seat diagnostics. Only public scene counts and the acting player's chosen card.
const perfLog=(()=>{
    const key='hs-ui-timings-v1',limit=150;let rows=[];
    try{const raw=sessionStorage.getItem(key);if(raw&&raw.length<512000){const saved=JSON.parse(raw);if(Array.isArray(saved))rows=saved.filter(r=>r&&typeof r==='object'&&r.stages_ms&&typeof r.path==='string').slice(-limit);}}catch{}
    for(const row of rows)if(row.status==='running')row.status='interrupted';
    const copy=value=>JSON.parse(JSON.stringify(value));
    function paint(){
        if(!$('performance-summary'))return;
        const latest=[...rows].reverse().find(r=>['action','opponent/step'].includes(r.path))||rows.at(-1);
        $('performance-summary').textContent=latest?`${latest.card_name||latest.action_type||latest.path} · ${latest.status==='running'?'处理中：'+latest.phase:latest.status==='interrupted'?'上次操作被刷新或中断':(latest.stages_ms.interaction_ms??latest.stages_ms.http_ms??0).toFixed(0)+' ms'}${latest.server_enabled?' · 前后端已关联':' · 仅前端/请求计时'}`:'尚无耗时记录。操作后会自动记录，可导出用于排查。';
        $('performance-records').textContent=JSON.stringify(rows.slice(-8),null,2);
    }
    function save(){try{sessionStorage.setItem(key,JSON.stringify(rows));}catch{}paint();}
    function scene(){
        if(!message?.observation)return{};
        const own=message.observation.players.find(p=>p.id===message.seat),other=message.observation.players.find(p=>p.id!==message.seat);
        return{seat:message.seat,turn:message.observation.turn,friendly_board:own.board.length,enemy_board:other.board.length,friendly_hand:own.hand.length,enemy_hand:other.hand.length};
    }
    function start(path,action){
        const c=message?.observation&&action?entities()[source(action)]:null;
        const row={ui_id:Array.from(crypto.getRandomValues(new Uint8Array(16)),n=>n.toString(16).padStart(2,'0')).join(''),at:new Date().toISOString(),path,
            action_type:action?.type,card_id:c?.card_id?.slice(0,120),card_name:c?name(c).slice(0,120):undefined,
            scene:scene(),visibility:document.visibilityState,status:'running',phase:'request',stages_ms:{},server_ms:{},started:performance.now()};
        rows.push(row);if(rows.length>limit)rows.shift();save();return row;
    }
    function failure(row,e){row.status='error';row.error_code=typeof e?.code==='string'?e.code:e?.name||'Error';save();}
    function stage(row,name,fn){
        row.phase=name;save();const started=performance.now();
        const done=()=>{row.stages_ms[name]=Math.round(((row.stages_ms[name]||0)+performance.now()-started)*1000)/1000;save();};
        try{const result=fn();if(result?.then)return result.then(value=>{done();return value;},e=>{done();failure(row,e);throw e;});done();return result;}
        catch(e){done();failure(row,e);throw e;}
    }
    function response(row,r){
        row.http_status=r.status;row.server_enabled=r.headers.get('X-UI-Diagnostics')==='1';
        row.request_id=r.headers.get('X-Request-ID')||undefined;
        for(const metric of (r.headers.get('Server-Timing')||'').split(',')){
            const match=metric.trim().match(/^([a-z_]+);dur=([0-9.]+)$/);
            if(match&&Number.isFinite(Number(match[2])))row.server_ms[match[1]]=Number(match[2]);
        }
    }
    function finish(row){
        row.stages_ms.interaction_ms=Math.round((performance.now()-row.started)*1000)/1000;delete row.started;
        row.end_visibility=document.visibilityState;if(row.status==='running')row.status='complete';row.phase='finished';save();
        if(row.server_enabled&&row.request_id&&token&&!['create','handoff'].includes(row.path)){
            const payload={};for(const k of ['ui_id','request_id','path','action_type','card_id','card_name','status','error_code','stages_ms','server_ms','scene'])if(row[k]!==undefined)payload[k]=row[k];
            // Raw fetch prevents telemetry from recursively logging itself. Failure never blocks play.
            void fetch('/api/diagnostics/client',{method:'POST',headers:{'Content-Type':'application/json',Authorization:'Bearer '+token},body:JSON.stringify(payload),keepalive:true}).then(async r=>{row.persisted=r.ok&&(await r.json()).recorded===true;save();}).catch(()=>{row.persisted=false;save();});
        }
    }
    function reset(){rows=[];try{sessionStorage.removeItem(key);}catch{}save();}
    function download(){
        const blob=new Blob([JSON.stringify({version:1,exported_at:new Date().toISOString(),records:rows},null,2)],{type:'application/json'});
        const url=URL.createObjectURL(blob),link=document.createElement('a');link.href=url;link.download='hearthstone-timings-'+new Date().toISOString().replaceAll(':','-')+'.json';link.click();setTimeout(()=>URL.revokeObjectURL(url),1000);
    }
    $('export-performance')?.addEventListener('click',download);
    window.hsUiDiagnostics={records:()=>copy(rows),download};paint();
    return{start,stage,response,finish,failure,reset,paint};
})();
function node(tag,text,cls){const n=document.createElement(tag);if(text!=null)n.textContent=text;if(cls)n.className=cls;return n;}
function button(text,fn){const n=node('button',text);n.disabled=busy;n.onclick=fn;return n;}
function clearView(){matchBar({});$('open-match').hidden=true;$('opponent-mode').disabled=false;choiceSelection=null;choiceMetadataMessage=null;releasedCardPose=null;cancelTabletopDrag(false);closeBranchChoice();closeCardLab(true);cardCatalog=null;stopBotTimer();botPaused=false;pauseAfterWork=false;botClientError='';hidePreview();clearTargetLine();clearEffects();$('interaction-hint').textContent='';$('interaction-options').replaceChildren();$('cancel-selection').hidden=true;selected=null;message=null;$('diagnostics').open=false;$('mana-feedback').textContent='';resetArmed=false;concedeArmed=false;for(const id of ['players','logs','actions','choice','source','type'])$(id).replaceChildren();$('dto').textContent='';$('game').hidden=true;$('curtain').hidden=true;$('welcome').hidden=false;}
async function api(path,body={},trace=null){
    const own=!trace,row=trace||perfLog.start(path),started=performance.now();
    try{
        const r=await perfLog.stage(row,'fetch_ms',()=>fetch('/api/'+path,{method:'POST',headers:{'Content-Type':'application/json',Authorization:'Bearer '+token,'X-UI-Trace-ID':row.ui_id},body:JSON.stringify(body)}));
        perfLog.response(row,r);const data=await perfLog.stage(row,'decode_ms',()=>r.json());row.stages_ms.http_ms=performance.now()-started;
        if(data.error){row.status='error';row.error_code=data.error;}
        if(!r.ok){if(data.error==='seat_session_required'){token='';sessionStorage.removeItem('hs-seat');clearView();throw new Error('原对局会话已失效。点击「创建 / 重置对局」即可开始新局，无需重启服务。');}const error=new Error(errors[data.error]||data.error);error.code=data.error;throw error;}
        return data;
    }catch(e){row.stages_ms.http_ms=performance.now()-started;perfLog.failure(row,e);throw e;}
    finally{if(own)perfLog.finish(row);}
}
Object.assign(errors,{invalid_preset:'此对局配置不可用。',invalid_request:'请求无效，请刷新局面。',action_budget_exhausted:'本次结算超过限制。',unsupported_rule:'此效果尚未支持，已保留原局面。'});
function saveToken(t){
    if(token!==t){
        perfLog.reset();
        cardCatalog=null;cardCatalogById.clear();cardCatalogRequest=null;
    }
    token=t;sessionStorage.setItem('hs-seat',t);
}
async function work(fn){if(busy)return;cancelTabletopDrag(false);clearEffects();stopBotTimer();busy=true;document.body.dataset.busy='true';document.body.dataset.presentationPhase='request';document.querySelectorAll('button').forEach(b=>b.disabled=true);$('test-mana').disabled=true;if(message&&!message.handoff)updateEnd();updateCardLabControls();updateBotControls();try{notice('');await fn();}catch(e){notice(e.message);}finally{busy=false;document.body.dataset.busy='false';document.body.dataset.presentationPhase='idle';document.querySelectorAll('button').forEach(b=>b.disabled=false);if(message&&!message.handoff){updateEnd();updateTestControls();}updateAssemblyControls();updateChoiceControls();updateBotControls();if(pauseAfterWork&&message&&!message.handoff){pauseAfterWork=false;void setOpponent('human');}else scheduleBot();}}
function name(c){
    if(!c)return '无';
    const recipe=assemblyRecipe(c.card_id);
    if(recipe)return (cardCatalogById.get(recipe.primary_card_id)?.name||'随从')+' · 拼装';
    return message.names?.[c.card_id]||c.card_id||'未知牌背';
}
async function loadCardCatalog(){
    if(cardCatalog)return cardCatalog;
    if(!cardCatalogRequest){
        const request=api('catalog').then(data=>{
            if(cardCatalogRequest===request){
                cardCatalog=data;
                for(const card of data.cards)cardCatalogById.set(card.id,card);
                Object.assign(artwork,data.card_art);
            }
            return data;
        }).finally(()=>{if(cardCatalogRequest===request)cardCatalogRequest=null;});
        cardCatalogRequest=request;
    }
    return cardCatalogRequest;
}
function assemblyRecipe(id){
    if(typeof id!=='string'||!id.startsWith('assemble:')||id.length>8192)return null;
    try{
        const encoded=id.slice(9).replace(/-/g,'+').replace(/_/g,'/');
        const row=JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(Uint8Array.from(atob(encoded.padEnd(Math.ceil(encoded.length/4)*4,'=')),c=>c.charCodeAt(0))));
        if(!row||Object.keys(row).sort().join(',')!=='half,primary_card_id,secondary_card_id,version'||row.version!=='assemble-face-v1'||!['top','bottom'].includes(row.half))return null;
        return [row.primary_card_id,row.secondary_card_id].every(value=>typeof value==='string'&&value.length>0&&!value.startsWith('assemble:'))?row:null;
    }catch{return null;}
}
function artworkFile(id){return artwork[id]||artwork[assemblyRecipe(id)?.primary_card_id]||null;}
function assemblyFragments(id){
    const card=cardCatalogById.get(id);if(!card)return null;
    // The client's explicit '&' delimiter is presentation data, never a rule predicate.
    const text=card.text.replace(/~[A-Z][A-Z0-9_]*/g,'').trim(),split=text.indexOf('&');
    if(split>=0&&text.indexOf('&',split+1)<0)return {top:text.slice(0,split).trim(),bottom:text.slice(split+1).trim()};
    // This older face omits the delimiter; its reviewed source has one Deathrattle.
    if(id==='WON_317'&&text.startsWith('亡语：'))return {top:'亡语：',bottom:text.slice(3).trim()};
    return null;
}
function assemblyPresentation(id){
    const recipe=assemblyRecipe(id);if(!recipe)return null;
    const primary=cardCatalogById.get(recipe.primary_card_id),donor=cardCatalogById.get(recipe.secondary_card_id);
    const top=assemblyFragments(recipe.half==='top'?recipe.secondary_card_id:recipe.primary_card_id);
    const bottom=assemblyFragments(recipe.half==='bottom'?recipe.secondary_card_id:recipe.primary_card_id);
    return {recipe,primary,donor,top:top?.top,bottom:bottom?.bottom,
        text:top&&bottom?[top.top,bottom.bottom].filter(Boolean).join('\n'):null};
}
function loadAssemblyPresentation(){
    if(cardCatalog||assemblyMetadataMessage===message)return;
    const expected=message;assemblyMetadataMessage=expected;
    void loadCardCatalog().then(()=>{
        if(message!==expected||message.handoff)return;
        // Refresh disclosed cards without clearing a target/position selection.
        const visible=entities();
        for(const element of document.querySelectorAll('#players .card[data-ref]')){
            const card=visible[element.dataset.ref];if(!assemblyRecipe(card?.card_id))continue;
            const body=element.querySelector('.card-body');let text=body.querySelector('.card-text');
            if(!text){text=node('span',null,'card-text');body.append(text);}text.textContent=cardText(card);
        }
        if(message.observation.pending_choice?.purpose==='assemble')renderChoice();
    }).catch(()=>{
        if(message===expected&&message.observation.pending_choice?.purpose==='assemble'){
            assemblyMetadataMessage=null;renderAssembleChoice(message.observation.pending_choice,true);
        }
    });
}
function entityMap(observation){const map={};for(const p of observation.players)for(const c of [p.hero,p.hero_power,p.weapon,...p.additional_hero_powers,...p.board,...p.hand,...p.quests,...p.secrets,...p.pending_plays])if(c)map[c.ref]=c;return map;}
function entities(){return entityMap(message.observation);}
function source(a){return a.card||a.attacker||a.power||a.location||a.minion||a.starship||a.object||'';}
function ref(r){if(!r)return '无';const c=entities()[r];return c?`${name(c)} (${r})`:r;}
function actionLabel(a){let s=types[a.type]||a.type;if(source(a))s+=' · '+ref(source(a));if(a.target)s+=' → '+ref(a.target);if(a.defender)s+=' → '+ref(a.defender);if(a.position!=null)s+=` · 第${a.position+1}个位置`;if(a.side)s+=' · '+(a.side==='enemy'?'对方战场':'己方战场');if(a.branch)s+=' · '+(a.branch_label||a.branch);if(a.action_id||a.ability_id)s+=' · '+(a.action_id||a.ability_id);if(a.magnetic_target)s+=' · 磁力 '+ref(a.magnetic_target);if(a.body_targets||a.body_route)s+=' · '+JSON.stringify(a.body_targets||a.body_route);return s;}
async function submit(a){
    let trace;
    await work(async()=>{
        if(a.type==='concede'&&!concedeArmed){concedeArmed=true;notice('再次点击认输将结束当前座位的对局。');return;}
        concedeArmed=false;hidePreview();clearTargetLine();
        trace=perfLog.start('action',a);
        const before=perfLog.stage(trace,'capture_ms',()=>capturePresentation());
        before.release=releasedCardPose?.ref===source(a)&&releasedCardPose.revision===message.revision?releasedCardPose:null;releasedCardPose=null;
        const waiting=waitingCard(before,a);
        try{
            const data=await api('action',{revision:message.revision,action:a},trace);waiting?.();
            if(data.accepted)await presentReply(before,data,a,trace);
            else{perfLog.stage(trace,'render_ms',()=>render(data));trace.status='rejected';trace.error_code=data.command_error;notice(errors[data.command_error]||data.command_error);}
        }finally{waiting?.();}
    });
    if(trace)perfLog.finish(trace);
}
const keywordNames={taunt:'嘲讽',divine_shield:'圣盾',charge:'冲锋',rush:'突袭',windfury:'风怒',mega_windfury:'超级风怒',stealth:'潜行',poisonous:'剧毒',lifesteal:'吸血',reborn:'复生',immune:'免疫',deathrattle:'亡语',battlecry:'战吼',spell_damage:'法术伤害',frozen:'冻结'};
Object.assign(keywordNames,{quest:'任务',questline:'任务线',sidequest:'支线任务',secret:'奥秘',combo:'连击',outcast:'流放',finale:'压轴',manathirst:'法力渴求',quickdraw:'快枪手',magnetic:'磁力',colossal:'巨型',herald:'兆示',invoke:'祈求',shatter:'碎裂',shattered:'碎片',echo:'回响',rewind:'回溯',casts_when_drawn:'抽到时施放',twinspell:'双生法术',miniaturize:'微缩',gigantify:'巨化',mini:'微型',gigantic:'巨化形态',spellburst:'法术迸发',frenzy:'暴怒',corrupt:'腐蚀',corrupted:'已腐蚀',infuse:'注能',infused:'已注能',immune_while_attacking:'攻击时免疫',cant_be_frozen:'无法被冻结',deathrattle_suppressor:'亡语无效',hero_power_suppressor:'英雄技能无效',elusive:'无法被法术或技能指定',starship_piece:'星舰组件',titan:'泰坦',old_god:'古神'});
const imbuedPowerIds=new Set(['EDR_847p','EDR_850p','EDR_851p','EDR_445p','EDR_449p','EDR_448p','END_000p','END_003p']);
function powerImbue(c){
    if(c?.kind!=='hero_power'||!imbuedPowerIds.has(c.card_id))return null;
    const owner=message?.observation?.players.find(p=>p.id===c.controller);
    if(!owner||![owner.hero_power,...(owner.additional_hero_powers||[])].some(p=>p?.ref===c.ref))return null;
    const progress=owner.imbue;
    return Number.isInteger(progress?.level)&&progress.level>=0?progress:null;
}
function cardText(c,imbue=powerImbue(c)){
    const assembled=assemblyPresentation(c?.card_id);
    if(assembled)return assembled.text||(cardCatalog?'上半段与下半段来自所选素材。':'正在读取拼装效果…');
    const text=message.card_texts?.[c.card_id];
    // These eight R-100 adapters all use the owner's public max(1, level) amount.
    // This formats the known card's text only; actions and resolution stay in the engine.
    const formatted=imbuedPowerIds.has(c.card_id)&&imbue&&text?text.replace(/\$?@/g,String(Math.max(1,imbue.level))):text;
    // '&' is the pinned client's dynamic-text marker, not a visible glyph.
    return formatted?.replace(/&(?![a-zA-Z#0-9]+;)/g,'');
}
function tauntFrame(){
    const ns='http://www.w3.org/2000/svg',svg=document.createElementNS(ns,'svg');
    svg.setAttribute('class','taunt-frame');svg.setAttribute('viewBox','0 0 100 120');svg.setAttribute('preserveAspectRatio','none');svg.setAttribute('aria-hidden','true');
    const shape='M 50 5 L 87 12 L 94 31 L 91 84 Q 83 103 50 115 Q 17 103 9 84 L 6 31 L 13 12 Z';
    for(const [color,width] of [['#27313a',11],['#d3e0e3',8],['#687d89',4],['#f6f8e9',1]]){
        const path=document.createElementNS(ns,'path');path.setAttribute('d',shape);path.setAttribute('fill','none');path.setAttribute('stroke',color);path.setAttribute('stroke-width',width);path.setAttribute('stroke-linejoin','round');svg.append(path);
    }
    return svg;
}
function minionStates(c,n){
    if(c.zone!=='board'||c.kind!=='minion')return;
    const keywords=c.keywords||[],shield=c.divine_shield===true||c.divine_shield?.active===true,ready=(message.actions||[]).some(a=>a.type==='attack'&&a.attacker===c.ref);
    n.classList.toggle('has-divine-shield',shield);n.classList.toggle('stealthed',keywords.includes('stealth'));
    n.classList.toggle('dormant',!!c.dormancy);n.classList.toggle('attack-ready',ready);
    const fresh=!!c.summoned_this_turn&&!c.attacks_this_turn&&!c.dormancy&&!ready&&!keywords.some(k=>k==='charge'||k==='rush');
    n.classList.toggle('sleeping',fresh);
    if(shield)n.append(node('span',null,'divine-bubble'));
    if(keywords.includes('stealth'))n.append(node('span',null,'stealth-veil'));
    if(c.dormancy){const seal=node('span',null,'dormant-seal');seal.append(node('b','☾'),node('small','休眠'+(c.dormancy.remaining_turns==null?'':` ${c.dormancy.remaining_turns}`)));n.append(seal);}
    if(fresh){const sleep=node('span','Z','sleep-runes');sleep.setAttribute('aria-hidden','true');n.append(sleep);}
    if(ready)n.append(node('span',null,'attack-ready-ring'));
    const marks=[['deathrattle','☠'],['reborn','↻'],['poisonous','☠'],['lifesteal','♥'],['windfury','≋'],['mega_windfury','≋'],['elusive','✧'],['immune','◇']];
    const rail=node('span',null,'state-rail');
    for(const [key,glyph] of marks)if(keywords.includes(key)||key==='deathrattle'&&c.has_deathrattle){
        const mark=node('span',glyph,'state-medallion state-'+key);mark.title=keywordNames[key];mark.setAttribute('aria-label',keywordNames[key]);rail.append(mark);
    }
    if(c.silenced){const mark=node('span','×','state-medallion state-silenced');mark.title='沉默';rail.append(mark);}
    if(rail.childNodes.length)n.append(rail);
    n.title=[name(c),...keywords.map(k=>keywordNames[k]||k),c.frozen?'冻结':'',fresh?'本回合刚召唤':'',c.dormancy?'休眠':''].filter(Boolean).join(' · ');
    if(c.health<c.max_health)n.querySelector('.health-orb')?.classList.add('damaged');
}
function card(c){
    const n=node('button',null,'card');n.type='button';n.disabled=busy;n.dataset.ref=c.ref;n.dataset.kind=c.kind||'unknown';n.dataset.zone=c.zone||'';
    const imbue=powerImbue(c);
    n.setAttribute('aria-label',name(c)+(imbue?`，灌注 ${imbue.level} 阶`:'')+(c.preparation?c.preparation.playable?'，预备就绪':'，已预备，本回合不能出牌':''));
    const art=node('span',null,'card-art');
    if(artworkFile(c.card_id)){const img=node('img');img.src='/assets/'+artworkFile(c.card_id);img.alt='';img.className='portrait';img.draggable=false;art.append(img);}
    else art.append(node('span',c.kind==='secret'?'?':'✦','art-fallback'));
    const body=node('span',null,'card-body');body.append(node('strong',name(c),'card-name'));
    const text=cardText(c,imbue);
    if(text)body.append(node('span',text,'card-text'));
    const onBoard=c.zone==='board',keywords=c.keywords||[],hasTaunt=c.kind==='minion'&&keywords.includes('taunt');
    const flags=[...keywords.filter(k=>!(hasTaunt&&k==='taunt')).map(k=>keywordNames[k]||k),c.frozen?'冻结':'',c.silenced?'沉默':'',c.dormancy?(c.dormancy.remaining_turns==null?'休眠':'休眠 '+c.dormancy.remaining_turns):''].filter(Boolean);
    if(flags.length)body.append(node('small',[...new Set(flags)].join(' · '),'card-flags'));
    n.append(art,body,node('span',({minion:'随从',spell:'法术',weapon:'武器',hero_power:'英雄技能',location:'地标',hero:'英雄'})[c.kind]||'','card-type'));
    if(c.cost)n.append(node('span',String(c.cost.amount),'cost-orb'));
    if(c.zone==='hand'&&c.preparation){
        const locked=!c.preparation.playable;
        n.classList.toggle('preparation-locked',locked);
        const status=node('span',locked?'已预备 · 本回合不能出牌':'预备就绪','preparation-status');
        status.title=locked?'预备已经结算；这张牌留在手中，本回合不能打出。':'已保留预备减费；是否可出牌以绿色高亮为准。';
        n.append(status);
    }
    if(['hero','minion','weapon'].includes(c.kind)&&c.attack!=null){
        if(c.attack>0||c.kind!=='hero')n.append(node('span',String(c.attack),'attack-orb'));
        n.append(node('span',String(c.kind==='weapon'?c.durability:c.health),'health-orb'+(c.kind==='weapon'?' durability-orb':'')));
    }else if((c.kind==='location'&&c.durability!=null)||c.durability)n.append(node('span',String(c.durability),'health-orb durability-orb'));
    if(c.armor)n.append(node('span',String(c.armor),'armor-orb'));
    n.classList.toggle('frozen',!!c.frozen);n.classList.toggle('taunt',hasTaunt);
    if(hasTaunt){
        // This badge describes the visible keyword; legal target highlights still come from actions.
        const inactive=!!c.dormancy||!!c.starship?.building||keywords.includes('stealth')||keywords.includes('immune');
        n.classList.toggle('taunt-guard',onBoard&&!inactive);n.classList.toggle('taunt-inactive',inactive);
        n.append(tauntFrame(),node('span','嘲讽','taunt-badge'));
    }
    if(c.kind==='location'&&onBoard&&c.location){
        const cooldown=c.location.cooldown_remaining,usable=(message.actions||[]).some(a=>a.type==='use_location'&&a.location===c.ref);
        n.dataset.cooldown=String(cooldown);n.classList.toggle('location-cooling',cooldown>0);n.classList.toggle('location-open',!!c.location.open);
        const status=node('span',cooldown>0?`冷却 ${cooldown}`:usable?'可使用':c.location.open?'已开启':'已关闭','location-status');
        status.title=cooldown>0?`还需经过本方 ${cooldown} 次回合开始`:'点击亮起的地标，再按提示选择目标';
        n.append(status);n.querySelector('.durability-orb')?.setAttribute('title','剩余耐久');
    }
    minionStates(c,n);
    n.classList.toggle('power-used',c.kind==='hero_power'&&c.uses_this_turn>=c.use_limit);
    if(imbue){
        n.dataset.imbueLevel=String(imbue.level);
        const badge=node('span',`灌注 ${imbue.level} 阶`,'imbue-badge');
        badge.title=`当前灌注 ${imbue.level} 阶`+(Number.isInteger(imbue.count)?`；累计灌注 ${imbue.count} 次`:'');
        n.append(badge);
    }
    n.onclick=()=>clickEntity(c.ref);
    n.onfocus=()=>{if(matchMedia('(hover:hover)').matches)schedulePreview(c,n);};n.onblur=hidePreview;
    n.addEventListener('pointerdown',e=>{
        if(e.pointerType==='touch'&&e.isPrimary&&!selected)schedulePreview(c,n,true);
    });
    n.addEventListener('contextmenu',e=>e.preventDefault());
    const wrap=node('div',null,'entity-wrap');wrap.append(n);
    // Keep hover stable when a fanned card lifts away from the pointer.
    wrap.onpointerenter=e=>{if(e.pointerType!=='touch')schedulePreview(c,n);};wrap.onpointerleave=hidePreview;
    return wrap;
}
function zone(label,cards,owner=null){
    const wrap=node('div',null,'card-zone');wrap.append(node('div',label,'hint'));
    const row=node('div',null,'zone');const visible=cards.filter(Boolean);row.style.setProperty('--hand-count',visible.length);
    wrap.style.setProperty('--count',Math.max(1,visible.length));
    visible.forEach((c,i)=>{
        if(owner!==null)row.append(positionButton(owner,i));
        const entity=card(c);entity.dataset.index=i;entity.dataset.count=visible.length;
        const offset=i-(visible.length-1)/2;
        entity.style.setProperty('--card-index',i);entity.style.setProperty('--hand-count',visible.length);
        entity.style.setProperty('--card-angle',`${offset*Math.min(3,14/Math.max(1,visible.length))}deg`);
        entity.style.setProperty('--card-lift',`${Math.abs(offset)*2}px`);
        row.append(entity);
    });
    if(owner!==null)row.append(positionButton(owner,visible.length));
    wrap.append(row);return wrap;
}
function player(p){
    const own=p.id===message.seat;
    const section=node('section',null,'player '+(own?'friendly':'enemy')+(p.id===message.observation.active_player?' active':''));
    section.dataset.playerId=p.id;
    const info=node('div',null,'player-info');info.append(node('span',`${own?'我方':'对手'} · 牌库 ${p.deck_count} / 手牌 ${p.hand.length}`));
    const mana=node('div',null,'mana-display');mana.append(node('strong',`${p.mana}/${p.max_mana}`));
    for(let i=0;i<Math.min(p.max_mana,10);i++)mana.append(node('span','◆',i<p.mana?'mana-crystal':'mana-crystal spent'));
    if(p.overload_locked||p.overload_owed)mana.append(node('small',`过载 ${p.overload_locked} / ${p.overload_owed}`));
    for(const [resource,amount] of Object.entries(p.resources||{}))if(amount){const chip=node('span',`${({corpses:'残骸'})[resource]||resource} ${amount}`,'resource-chip');chip.title='当前可用'+(({corpses:'残骸'})[resource]||resource);mana.append(chip);}
    info.append(mana);section.append(info);
    const deck=node('div',null,'deck-pile');deck.dataset.owner=p.id;deck.setAttribute('aria-label',`牌库剩余 ${p.deck_count} 张`);deck.append(node('span',String(p.deck_count),'deck-count'));section.append(deck);
    const heroRow=node('div',null,'hero-row');const weapon=node('div',null,'weapon-slot');if(p.weapon)weapon.append(card(p.weapon));
    const hero=node('div',null,'hero-slot');hero.append(card(p.hero));
    const powers=node('div',null,'powers-slot');for(const c of [p.hero_power,...p.additional_hero_powers].filter(Boolean))powers.append(card(c));heroRow.append(weapon,hero,powers);
    const board=zone('',p.board,p.id);board.classList.add('battle-row');
    if(own){section.append(board,heroRow);const hand=zone('你的手牌 · 拖动或点击出牌',p.hand);hand.classList.add('hand');section.append(hand);}
    else{const backs=node('div',null,'opponent-hand');for(const c of p.hand){const b=node('div',null,'card-back');b.dataset.ref=c.ref;b.title=c.card_id?name(c):'对方手牌';if(c.card_id)b.append(node('small',name(c)));backs.append(b);}section.append(backs,heroRow,board);}
    if(p.secrets.length||p.quests.length)section.append(zone('奥秘 / 任务',[...p.secrets,...p.quests]));
    if(p.pending_plays.length)section.append(zone('结算中的出牌',p.pending_plays));
    return section;
}
function renderActions(){const actions=(message.actions||[]).filter(a=>a.type!=='select_choice'&&(!$('type').value||a.type===$('type').value)&&(!$('source').value||source(a)===$('source').value));$('actions').replaceChildren(...actions.map(a=>button(actionLabel(a),()=>submit(a))));if(!actions.length)$('actions').append(node('p','当前筛选没有合法操作。','hint'));}
function updateEnd(){
    const button=$('end'),observation=message?.observation;
    const complete=Array.isArray(message?.actions)&&message.error===null;
    const actions=complete?message.actions:[];
    const ownTurn=!!observation&&!message.handoff&&observation.status==='playing'&&observation.active_player===message.seat&&!observation.pending_choice;
    const enabled=ownTurn&&complete&&actions.some(action=>action.type==='end_turn');
    const ready=!busy&&enabled&&!actions.some(action=>action.type!=='end_turn'&&action.type!=='concede');
    button.disabled=busy||!enabled;
    button.classList.toggle('ready-to-end',ready);
    button.textContent=observation&&observation.status!=='playing'?'对局结束':observation&&observation.active_player!==message.seat?'对手回合':'结束回合';
    const hint=ready?'没有其他可用操作，点击结束回合':busy?'操作处理中':message?.handoff?'请先完成座位交接':observation?.status!=='playing'?'当前无法结束回合':observation.pending_choice?'请先完成当前选择':!ownTurn?'等待对手操作':!complete?'合法操作尚未完整加载':enabled?'结束当前回合':'当前无法结束回合';
    button.title=hint;
    button.setAttribute('aria-label',button.textContent+'，'+hint);
}
function updateTestControls(){
    const enabled=!!message?.test_controls?.mana_enabled&&!busy;
    for(const id of ['test-mana','apply-mana','mana-ten'])$(id).disabled=!enabled;
    const reason=message?.test_controls?.mana_reason;
    $('mana-help').textContent=manaReasons[reason]||'同时设置可用法力和法力上限；出牌后正常扣费。';
    updateCardLabControls();
}
function closeCardLab(clear=false){
    if($('card-lab').open)$('card-lab').close();
    $('card-lab-feedback').textContent='';
    if(clear){$('card-search').value='';$('card-results').replaceChildren();$('card-lab-count').textContent='';$('card-lab-window').textContent='';}
}
async function openCardLab(){
    if(busy||!message||message.handoff)return;
    selected=null;paintSelection();hidePreview();notice('');
    $('card-lab-feedback').textContent='';$('card-lab').showModal();
    await work(async()=>{
        try{
            await loadCardCatalog();
            $('card-kind').replaceChildren(new Option('所有类型',''),...[...new Set(cardCatalog.cards.map(c=>c.type))].sort().map(t=>new Option(cardKindNames[t]||t,t)));
            $('card-lab-scope').textContent=`已接入 ${cardCatalog.total} 张卡牌，其中 ${cardCatalog.addable_count} 项可加入手牌。${cardCatalog.scope_note}`;
            renderCardCatalog();
        }catch(e){if($('card-lab').open)$('card-lab-feedback').textContent=e.message;throw e;}
    });
    if($('card-lab').open)$('card-search').focus();
}
function renderCardCatalog(){
    if(!cardCatalog)return;
    const query=$('card-search').value.trim().toLocaleLowerCase(),kind=$('card-kind').value;
    const matches=cardCatalog.cards.filter(c=>(!kind||c.type===kind)&&(!$('card-addable-only').checked||c.can_add)&&(!query||`${c.name} ${c.id} ${c.text}`.toLocaleLowerCase().includes(query)));
    $('card-results').replaceChildren();
    let shown=0;
    const more=button('显示更多',appendPage);
    function appendPage(){
        more.remove();
        for(const c of matches.slice(shown,shown+120)){
            const tile=node('article',null,'lab-card');tile.dataset.cardId=c.id;
            const heading=node('div',null,'lab-card-heading');
            const cost=node('span',c.cost==null?'—':String(c.cost),'lab-cost');cost.title=c.cost_resource&&c.cost_resource!=='mana'?c.cost_resource:'印刷费用';
            if(artwork[c.id]){const art=node('img',null,'lab-card-portrait');art.src='/assets/'+artwork[c.id];art.alt='';art.loading='lazy';art.decoding='async';heading.append(art);}
            const title=node('div');title.append(node('h3',c.name),node('small',`${cardKindNames[c.type]||c.type} · ${c.id}`));
            heading.append(cost,title);tile.append(heading,node('p',c.text||'无印刷效果文字。','lab-card-text'));
            if(c.note){const details=node('details',null,'lab-card-note');details.append(node('summary','实验范围说明'),node('p',c.note));tile.append(details);}
            const add=button('加入手牌',()=>addTestCard(c));add.type='button';add.dataset.addCard=c.id;add.dataset.addable=String(c.can_add);add.setAttribute('aria-label',`加入手牌：${c.name}`);
            if(!c.can_add){add.textContent=handReasons[c.disabled_reason]||'不能直接加入手牌';add.title=c.disabled_reason||'';}
            tile.append(add);$('card-results').append(tile);
        }
        if(!matches.length)$('card-results').append(node('p','没有匹配项。试试其他名称或 ID，或取消「可加入手牌」筛选。尚未接入的正式卡牌不在此目录中。','lab-empty'));
        shown=Math.min(shown+120,matches.length);
        $('card-lab-count').textContent=shown<matches.length?`已显示 ${shown} / ${matches.length} 项`:`找到 ${matches.length} 项`;
        if(shown<matches.length)$('card-results').append(more);
        updateCardLabControls();
    }
    appendPage();
}
function updateCardLabControls(){
    const controls=message?.test_controls;
    $('open-card-lab').disabled=busy||!message||!!message.handoff||!controls||!Object.hasOwn(controls,'hand_enabled');
    for(const b of $('card-results').querySelectorAll('button[data-add-card]'))b.disabled=busy||!controls?.hand_enabled||b.dataset.addable!=='true';
    const own=message?.observation?.players.find(p=>p.id===message.seat);
    $('card-lab-window').textContent=own?(controls?.hand_enabled?`加入我方手牌 · 当前 ${own.hand.length} 张`:(handReasons[controls?.hand_reason]||'当前不能加入手牌。')):'';
    // Closing a read-only catalog is safe even while an accepted request finishes.
    $('close-card-lab').disabled=false;
}
async function addTestCard(c){
    if(busy||!message?.test_controls?.hand_enabled||!c.can_add)return;
    await work(async()=>{
        $('card-lab-feedback').textContent=`正在加入「${c.name}」…`;
        try{
            const data=await api('test/hand',{revision:message.revision,card_id:c.id});render(data);
            $('card-lab-feedback').textContent=`已加入「${c.name}」。可继续选牌，或返回对战从手牌打出。`;
        }catch(e){
            if(message&&!message.handoff)render(await api('view'));
            if($('card-lab').open)$('card-lab-feedback').textContent=handReasons[e.code]||e.message;
            throw e;
        }
    });
}
async function setTestMana(value){
    if(!Number.isInteger(value)||value<0||value>10)return notice(errors.invalid_mana);
    await work(async()=>{
        try {
            const data=await api('test/mana',{revision:message.revision,mana:value});
            render(data);
            $('mana-feedback').textContent=`已设为 ${value}/${value} 法力`;
        } catch(e) {
            if(message&&!message.handoff)render(await api('view'));
            throw e;
        }
    });
}
function stopBotTimer(){clearTimeout(botTimer);botTimer=null;botGeneration++;}
function updateBotControls(){
    const opponent=message?.opponent, ai=opponent?.mode==='ai';
    const failed=!!(opponent?.error||botClientError);
    if(message?.matchup){
        $('opponent-mode').disabled=busy;
        $('switch').hidden=true;
        $('bot-control').hidden=message.observation.status!=='playing';
        $('bot-control').textContent=failed?'重试模型':pauseAfterWork?'暂停中…':ai?'暂停':'继续';
        $('bot-control').disabled=pauseAfterWork||busy&&(!ai||failed);
        return;
    }
    if(opponent)$('opponent-mode').value=opponent.mode;
    $('opponent-mode').disabled=busy||!!message?.handoff;
    $('switch').hidden=ai;
    $('bot-control').hidden=!ai||!!message?.handoff;
    $('bot-control').textContent=pauseAfterWork?'正在暂停…':botPaused?'重试暂停':failed?'重试托管':'暂停托管';
    // Pausing is local and immediate, even while the current request animates.
    $('bot-control').disabled=pauseAfterWork||(busy&&(failed||botPaused));
}
async function setOpponent(mode){
    if(!message||message.handoff)return;
    await work(async()=>{
        try{
            const data=await api('opponent',{revision:message.revision,ticket:message.opponent.ticket,mode});
            botClientError='';botPaused=false;pauseAfterWork=false;render(data);
        }catch(e){
            botClientError=e.message;
            if(message&&!message.handoff)render(await api('view'));
            throw e;
        }
    });
}
function scheduleBot(){
    stopBotTimer();
    if(!$('welcome').hidden||busy||botPaused||botClientError||!message||message.handoff||message.opponent?.mode!=='ai'||!message.opponent.can_step||message.opponent.error)return;
    const generation=botGeneration;
    botTimer=setTimeout(()=>{botTimer=null;if(generation===botGeneration)void stepOpponent();},message.matchup?Number($('pace').value):450);
}
async function stepOpponent(){
    if(busy||botPaused||!message?.opponent?.can_step||message.handoff)return;
    let trace;
    await work(async()=>{
        try{
            trace=perfLog.start('opponent/step');
            const before=perfLog.stage(trace,'capture_ms',()=>capturePresentation());
            const data=await api('opponent/step',{revision:message.revision,ticket:message.opponent.ticket},trace);
            if(data.opponent_acted)await presentReply(before,data,null,trace);
            else perfLog.stage(trace,'render_ms',()=>render(data));
            if(data.opponent.error){trace.status='error';trace.error_code=data.opponent.error;notice(botErrorText(data.opponent.error));}
        }catch(e){
            if(['stale_observation','stale_opponent_step'].includes(e.code)&&message){render(await api('view'));return;}
            botClientError=e.message;notice('托管已暂停：'+e.message);
        }
    });
    if(trace)perfLog.finish(trace);
}
function botErrorText(code){return '托管已暂停：'+(errors[code]||'当前操作无法继续。可重试托管，或切换双人手动。');}
const eventNames={turn_started:'回合开始',turn_ended:'回合结束',card_committed:'出牌',attack_finished:'攻击',card_drawn:'抽牌',card_added_to_hand:'获得手牌',card_returned:'返回手牌',minion_summoned:'召唤',minion_died:'随从死亡',damage_dealt:'伤害',healed:'治疗',secret_set:'设置奥秘',secret_revealed:'奥秘触发',location_destroyed:'地标移除',choice_made:'选择',hero_power_started:'英雄技能',location_used:'使用地标',minion_ability_started:'随从能力'};
function render(data){
    releasedCardPose=null;
    cancelTabletopDrag(false);
    if(data.card_art)Object.assign(artwork,data.card_art);
    if(data.preset&&!data.matchup&&(!message||message.handoff||message.matchup))$('preset').value=data.preset;
    closeBranchChoice();hidePreview();clearTargetLine();selected=null;message=data;
    $('mana-feedback').textContent='';
    $('welcome').hidden=true;$('curtain').hidden=!data.handoff;$('game').hidden=!!data.handoff;
    matchBar(data);
    if(data.handoff){closeCardLab(true);$('handoff-title').textContent=`请玩家${data.seat}接手`;return;}
    const o=data.observation;
    const phase=o.status!=='playing'?(o.winner?'玩家'+o.winner+'获胜':'对局结束 / 平局'):o.opening_stage&&o.opening_stage!=='complete'?'起手换牌':o.active_player===data.seat?'你的回合':data.opponent?.mode==='ai'?'电脑回合':'对手回合 · 请交接座位';
    if(!data.matchup)$('status').textContent=`第 ${o.turn} 回合 · ${phase} · 座位 ${data.seat}`;
    $('test-mana').value=o.players.find(p=>p.id===data.seat).mana;
    $('players').replaceChildren(...[...o.players].sort((a,b)=>(a.id===data.seat)-(b.id===data.seat)).map(player));
    $('type').replaceChildren(new Option('所有操作',''),...Object.keys(types).map(t=>new Option(types[t],t)));
    const map=entities();$('source').replaceChildren(new Option('所有来源',''),...Object.keys(map).map(r=>new Option(ref(r),r)));
    $('action-count').textContent=`(${data.actions?.length??'未完整枚举'})`;$('fallback').hidden=!data.error;
    renderActions();renderChoice();paintSelection();
    if(!cardCatalog&&Object.values(entities()).some(card=>assemblyRecipe(card.card_id)))loadAssemblyPresentation();
    $('logs').replaceChildren(...data.events.map(e=>node('p',`${e.sequence} · ${eventNames[e.kind]||e.kind}${e.player_id?' · 玩家'+e.player_id:''}${e.source?.card_id?' · '+name(e.source):e.card_id?' · '+name(e):''}${e.target?' → '+name(e.target):''}${e.amount!=null?' · '+e.amount:''}`)));
    $('logs').scrollTop=$('logs').scrollHeight;$('dto').textContent=JSON.stringify(data,null,2);
    if(data.error)notice(errors[data.error]||data.error);
    updateEnd();updateTestControls();updateBotControls();
    if(data.opponent?.error)notice(botErrorText(data.opponent.error));
}
// Choice faces use only disclosed options, their public previews and printed catalog data.
function choiceFace(option,{title,text,sourceCard}={}){
    const disclosed=sourceCard||entities()[option.entity?.ref],preview=option.preview,meta=cardCatalogById.get(option.card_id);
    const face=node('article',null,'choice-card-face'),picture=node('span',null,'choice-portrait');
    if(artworkFile(option.card_id)){const img=node('img');img.src='/assets/'+artworkFile(option.card_id);img.alt='';img.draggable=false;picture.append(img);}
    else picture.append(node('span','✦','art-fallback'));
    const heading=title||preview?.display_name||meta?.name||message.names?.[option.card_id]||option.label;
    face.append(picture,node('strong',heading,'choice-card-name'));
    const copy=text??(disclosed?cardText(disclosed):meta?.text||message.card_texts?.[option.card_id]||option.label);
    face.append(node('span',copy,'choice-card-text'));
    const kind=disclosed?.kind||meta?.type;
    face.append(node('small',cardKindNames[kind]||'','choice-card-type'));
    const cost=disclosed?.cost?.amount??preview?.cost??meta?.cost;
    if(cost!=null){const orb=node('span',String(cost),'cost-orb');orb.title=disclosed||preview?'当前可见费用':'印刷费用';face.append(orb);}
    const attack=disclosed?.attack??preview?.attack,health=disclosed?.health??preview?.health;
    if(kind==='minion'&&attack!=null)face.append(node('span',String(attack),'attack-orb'));
    if(kind==='minion'&&health!=null)face.append(node('span',String(health),'health-orb'));
    return face;
}
function choiceKey(c){return token+':'+message.revision+':'+c.ref;}
function updateChoiceControls(){
    const c=message?.observation?.pending_choice,state=choiceSelection;
    if(!c?.options||!$('choice').classList.contains('game-choice')||state?.key!==choiceKey(c))return;
    const count=state.refs.size,valid=count>=c.min_count&&count<=c.max_count;
    for(const input of $('choice').querySelectorAll('input'))input.disabled=busy;
    for(const b of $('choice').querySelectorAll('button'))b.disabled=busy||(b.dataset.choiceConfirm!=null&&!valid);
    for(const input of $('choice').querySelectorAll('input')){input.checked=state.refs.has(input.value);input.closest('.choice-option').classList.toggle('picked',input.checked);}
    const counter=$('choice').querySelector('.choice-counter');
    if(counter)counter.textContent=c.purpose==='mulligan'?`替换 ${count} 张，其余保留`:c.max_count===1?'点击一张卡牌选择':`已选 ${count} 项 · 需要 ${c.min_count}–${c.max_count} 项`;
    if(state.needsFocus&&!busy){state.needsFocus=false;$('choice').querySelector(state.hidden?'.choice-hide':'button:not(:disabled),input:not(:disabled)')?.focus({preventScroll:true});}
}
function renderChoice(){
    const c=message.matchup?.mode==='watch'?null:message.observation.pending_choice,panel=$('choice');
    panel.classList.remove('assemble-choice','assembly-hidden','game-choice','mulligan-choice','choice-hidden');
    for(const attr of ['role','aria-modal','aria-labelledby'])panel.removeAttribute(attr);
    panel.hidden=!c;panel.replaceChildren();
    if(!c){assemblySelection=null;choiceSelection=null;return;}
    if(!c.options){
        assemblySelection=null;choiceSelection=null;
        if(message.matchup||message.opponent?.mode==='ai'){panel.hidden=true;return;}
        panel.append(node('h2',`等待玩家${c.player_id}选择。`),button('交接座位',()=>$('switch').click()));return;
    }
    if(c.purpose==='assemble'&&c.min_count===1&&c.max_count===1&&c.options.some(option=>assemblyRecipe(option.card_id))){
        choiceSelection=null;renderAssembleChoice(c);if(!cardCatalog)loadAssemblyPresentation();return;
    }
    assemblySelection=null;
    const key=choiceKey(c),mulligan=c.purpose==='mulligan',single=!mulligan&&c.min_count===1&&c.max_count===1;
    if(choiceSelection?.key!==key)choiceSelection={key,refs:new Set(),hidden:false,needsFocus:true};
    const state=choiceSelection;
    panel.classList.add('game-choice');panel.classList.toggle('mulligan-choice',mulligan);panel.classList.toggle('choice-hidden',state.hidden);
    panel.setAttribute('role','dialog');panel.setAttribute('aria-modal',String(!state.hidden));panel.setAttribute('aria-labelledby','choice-heading');
    const heading=node('h2',mulligan?'选择起始手牌':c.prompt);heading.id='choice-heading';panel.append(heading);
    panel.append(node('p',mulligan?'点击要替换的卡牌；再次点击可保留。':single?'点击卡面完成选择。':'点击卡面选择，再确认。','choice-instruction'));
    const row=node('div',null,'choice-cards');row.style.setProperty('--choice-count',c.options.length);
    const commit=refs=>{if(!busy&&refs.length>=c.min_count&&refs.length<=c.max_count)submit({type:'select_choice',choice:c.ref,options:refs});};
    for(const option of c.options){
        const tile=node(single?'button':'label',null,'choice-option'+(option.card_id?' has-face':' text-option'));
        tile.dataset.choiceRef=option.ref;
        if(single){tile.type='button';tile.setAttribute('aria-label',option.label);tile.onclick=()=>commit([option.ref]);}
        else{
            const input=node('input');input.type='checkbox';input.value=option.ref;input.setAttribute('aria-label',option.label);
            input.onchange=()=>{
                if(busy){input.checked=state.refs.has(option.ref);return;}
                if(input.checked&&state.refs.size>=c.max_count){input.checked=false;notice(`最多选择 ${c.max_count} 项。`);return;}
                input.checked?state.refs.add(option.ref):state.refs.delete(option.ref);notice('');updateChoiceControls();
            };tile.append(input);
        }
        if(option.card_id)tile.append(choiceFace(option));else tile.append(node('strong',option.label,'choice-effect-label'));
        if(mulligan){const cross=node('span','×','mulligan-cross');cross.setAttribute('aria-hidden','true');tile.append(cross,node('span','替换','mulligan-replace'));}
        else if(!single)tile.append(node('span','✓','choice-check'));
        row.append(tile);
    }
    panel.append(row,node('p','','choice-counter'));
    if(!single){const confirm=button(mulligan?'确认起手牌':'确认选择',()=>commit(c.options.filter(o=>state.refs.has(o.ref)).map(o=>o.ref)));confirm.dataset.choiceConfirm='';panel.append(confirm);}
    const hide=button(state.hidden?'继续选择':'查看战场',()=>{
        if(busy)return;state.hidden=!state.hidden;panel.classList.toggle('choice-hidden',state.hidden);panel.setAttribute('aria-modal',String(!state.hidden));hide.textContent=state.hidden?'继续选择':'查看战场';hide.setAttribute('aria-expanded',String(!state.hidden));hide.focus({preventScroll:true});
    });hide.className='choice-hide';hide.setAttribute('aria-expanded',String(!state.hidden));panel.append(hide);
    updateChoiceControls();
    if(!cardCatalog&&choiceMetadataMessage!==message){
        const expected=message;choiceMetadataMessage=expected;
        void loadCardCatalog().then(()=>{if(message===expected&&!message.handoff)renderChoice();}).catch(()=>{});
    }
}
function assemblyChoiceKey(choice){return token+':'+message.revision+':'+choice.ref;}
function updateAssemblyControls(){
    const panel=$('choice'),choice=message?.observation?.pending_choice;
    if(!choice||!panel.classList.contains('assemble-choice'))return;
    const state=assemblySelection?.key===assemblyChoiceKey(choice)?assemblySelection:null;
    for(const half of panel.querySelectorAll('[data-assemble-half]'))half.disabled=busy||!half.dataset.choiceRef;
    for(const keep of panel.querySelectorAll('.assembly-keep'))keep.disabled=busy;
    const confirm=panel.querySelector('[data-assemble-confirm]');
    if(confirm)confirm.disabled=busy||!state||!choice.options?.some(option=>option.ref===state.optionRef);
}
function assemblyView(){
    const choice=message?.observation?.pending_choice,state=assemblySelection;
    if(!choice?.options||choice.purpose!=='assemble'||state?.key!==assemblyChoiceKey(choice))return null;
    return {selected_option:state.optionRef,hidden:state.hidden,
        can_confirm:!busy&&!state.hidden&&choice.options.some(option=>option.ref===state.optionRef)};
}
function renderAssembleChoice(choice,failed=false){
    const key=assemblyChoiceKey(choice),focusRef=document.activeElement?.dataset.choiceRef;
    if(assemblySelection?.key!==key)assemblySelection={key,optionRef:null,hidden:false};
    const state=assemblySelection,selectedOption=choice.options.find(option=>option.ref===state.optionRef);
    const first=choice.options.map(option=>assemblyPresentation(option.card_id)).find(Boolean);
    const primaryId=first?.recipe.primary_card_id,primary=cardCatalogById.get(primaryId);
    const primaryName=primary?.name||message.names?.[choice.options[0].card_id]||'原随从';
    const original=assemblyFragments(primaryId),selected=assemblyPresentation(selectedOption?.card_id);
    const preview=selectedOption?.preview||choice.options[0].preview;
    const panel=$('choice');panel.replaceChildren();panel.classList.add('assemble-choice');panel.classList.toggle('assembly-hidden',state.hidden);
    panel.setAttribute('role','dialog');panel.setAttribute('aria-modal',String(!state.hidden));panel.setAttribute('aria-labelledby','assemble-title');
    const heading=node('div',null,'assembly-heading'),title=node('h2','选择一项替换');title.id='assemble-title';
    heading.append(title,node('p','点选左右的一个效果，预览后完成拼装'));panel.append(heading);
    const groups=new Map();
    for(const option of choice.options){
        const recipe=assemblyRecipe(option.card_id);if(!recipe)continue;
        if(!groups.has(recipe.secondary_card_id))groups.set(recipe.secondary_card_id,{id:recipe.secondary_card_id,options:{}});
        groups.get(recipe.secondary_card_id).options[recipe.half]=option;
    }
    const donors=[...groups.values()],stage=node('div',null,'assembly-stage');
    const makeDonor=(donor,side)=>{
        if(!donor)return node('div',null,'assembly-empty');
        const material=cardCatalogById.get(donor.id),sourceName=material?.name||donor.options.top?.label.replace(/：替换上半段$/,'')||donor.options.bottom?.label.replace(/：替换下半段$/,'')||'素材';
        const fragments=assemblyFragments(donor.id),card=node('article',null,'assembly-donor '+side);card.dataset.donorId=donor.id;
        const portrait=node('div',null,'assembly-donor-portrait');
        if(artworkFile(donor.id)){const image=node('img');image.src='/assets/'+artworkFile(donor.id);image.alt='';image.draggable=false;portrait.append(image);}
        portrait.append(node('span','✦','assembly-gem'));card.append(portrait,node('strong',sourceName,'assembly-donor-name'));
        for(const half of ['top','bottom']){
            const option=donor.options[half],label=half==='top'?'上半段':'下半段';
            const text=fragments?.[half]??(cardCatalog?'此卡的'+label+'文本':'正在读取效果…');
            const effect=node('button',text||'无文本','assembly-effect'+(option?' available':' unavailable')+(option&&state.optionRef===option.ref?' selected':''));
            effect.type='button';effect.dataset.assembleHalf=half;
            if(option)effect.dataset.choiceRef=option.ref;
            effect.setAttribute('aria-label',sourceName+'的'+label+'：'+(text||'无文本'));
            effect.setAttribute('aria-pressed',String(!!option&&state.optionRef===option.ref));
            if(!option)effect.title='这半段当前不可替换';
            effect.onclick=()=>{if(!option||busy)return;state.optionRef=option.ref;renderAssembleChoice(choice,failed);};
            card.append(effect);
        }
        return card;
    };
    stage.append(makeDonor(donors[0],'left'));
    const middle=node('div',null,'assembly-center-wrap');
    const main=node('article',null,'assembly-main-card');main.dataset.primaryId=primaryId||'';
    const picture=node('div',null,'assembly-main-portrait');
    if(artworkFile(primaryId)){const image=node('img');image.src='/assets/'+artworkFile(primaryId);image.alt='';image.draggable=false;picture.append(image);}
    main.append(picture,node('strong',primaryName,'assembly-main-name'));
    const effects=node('div',null,'assembly-preview-text');effects.setAttribute('aria-live','polite');
    for(const half of ['top','bottom']){
        const text=selected?.[half]??original?.[half]??(cardCatalog?'原随从的'+(half==='top'?'上半段':'下半段'):'正在读取效果…');
        const slot=node('div',text||'无文本','assembly-main-effect'+(selected?.recipe.half===half?' replaced':''));
        slot.dataset.previewHalf=half;effects.append(slot);
    }
    main.append(effects,node('span','随从','assembly-type'));
    if(preview)main.append(node('span',String(preview.cost),'assembly-cost'),node('span',String(preview.attack),'assembly-attack'),node('span',String(preview.health),'assembly-health'));
    middle.append(main);
    const confirm=node('button','拼装','assembly-confirm');confirm.type='button';confirm.dataset.assembleConfirm='';
    confirm.onclick=()=>{
        const option=choice.options.find(item=>item.ref===state.optionRef);
        if(option)submit({type:'select_choice',choice:choice.ref,options:[option.ref]});
    };
    middle.append(confirm);stage.append(middle,makeDonor(donors[1],'right'));panel.append(stage);
    const controls=node('div',null,'assembly-controls'),hide=node('button',state.hidden?'显示拼装':'隐藏','assembly-hide');hide.type='button';hide.dataset.assembleHide='';
    hide.setAttribute('aria-expanded',String(!state.hidden));
    hide.onclick=()=>{
        state.hidden=!state.hidden;panel.classList.toggle('assembly-hidden',state.hidden);panel.setAttribute('aria-modal',String(!state.hidden));
        hide.textContent=state.hidden?'显示拼装':'隐藏';hide.setAttribute('aria-expanded',String(!state.hidden));
    };
    controls.append(hide);
    for(const option of choice.options.filter(item=>!assemblyRecipe(item.card_id))){
        const keep=node('button',option.label,'assembly-keep');keep.type='button';keep.dataset.choiceRef=option.ref;
        keep.setAttribute('aria-pressed',String(state.optionRef===option.ref));keep.onclick=()=>{if(busy)return;state.optionRef=option.ref;renderAssembleChoice(choice,failed);};controls.append(keep);
    }
    panel.append(controls,node('p',selectedOption?'已选择：'+selectedOption.label:'选择一个效果拼入原随从','assembly-feedback'));
    if(failed){
        const retry=node('button','卡面文字暂未加载 · 点击重试','assembly-retry');
        retry.onclick=()=>{assemblyMetadataMessage=null;loadAssemblyPresentation();};panel.append(retry);
    }
    updateAssemblyControls();
    if(focusRef)panel.querySelector('[data-choice-ref="'+focusRef+'"]')?.focus({preventScroll:true});
}
$('create').onclick=()=>work(async()=>{if(message&&!resetArmed&&$('welcome').hidden){resetArmed=true;notice('再次点击创建 / 重置对局将重新开局。');return;}resetArmed=false;const d=await api('create',{preset:$('preset').value,opponent:$('opponent-mode').value});saveToken(d.token);botPaused=false;pauseAfterWork=false;botClientError='';render(await api('view'));});
$('opponent-mode').onchange=()=>{if(message&&!message.handoff&&$('welcome').hidden)void setOpponent($('opponent-mode').value);};
$('bot-control').onclick=()=>{
    if(message?.matchup&&message.opponent.mode!=='ai'){void setOpponent('ai');return;}
    if(botPaused){void setOpponent('human');return;}
    if(message?.opponent?.error||botClientError){void setOpponent('ai');return;}
    botPaused=true;pauseAfterWork=busy;stopBotTimer();updateBotControls();
    if(!busy)void setOpponent('human');
};
$('mana-form').onsubmit=e=>{e.preventDefault();if($('test-mana').reportValidity())setTestMana(Number($('test-mana').value));};
$('mana-ten').onclick=()=>setTestMana(10);
$('open-card-lab').onclick=openCardLab;
$('close-card-lab').onclick=()=>closeCardLab();
$('card-search').oninput=renderCardCatalog;
$('card-kind').onchange=renderCardCatalog;
$('card-addable-only').onchange=renderCardCatalog;
$('card-lab').addEventListener('cancel',()=>{$('card-lab-feedback').textContent='';});
$('refresh').onclick=()=>work(async()=>render(await api('view')));
$('switch').onclick=()=>work(async()=>{const d=await api('handoff');saveToken(d.token);$('diagnostics').open=false;hidePreview();clearTargetLine();clearEffects();selected=null;message=null;$('players').replaceChildren();$('logs').replaceChildren();$('dto').textContent='';$('actions').replaceChildren();$('choice').replaceChildren();$('source').replaceChildren();$('type').replaceChildren();$('interaction-hint').textContent='等待接手';$('interaction-options').replaceChildren();render(d);});
$('ready').onclick=()=>work(async()=>render(await api('ready')));
$('end').onclick=()=>submit({type:'end_turn'});$('fallback').onclick=$('end').onclick;
$('source').onchange=renderActions;$('type').onchange=renderActions;
initArena();
if(token)work(async()=>render(await api('view')));



// Direct interaction projects exact engine actions; it never calculates legality.
function aimFields(a){
    const fields=Array.isArray(a.targets)&&a.targets.length?a.targets.map((ref,i)=>({key:'targets.'+i,ref,label:`目标 ${i+1}`})):
        [{key:a.type==='attack'?'defender':'target',ref:a.type==='attack'?a.defender:a.target,label:'目标'}];
    for(const [i,entry] of (a.body_targets||[]).entries())fields.push({key:'body.'+entry.body,ref:entry.target,label:`效果目标 ${i+1}`});
    return fields;
}
function targetOf(a){return aimFields(a).find(f=>f.ref)?.ref;}
function aimSlots(actions){const slots=new Map();for(const a of actions)for(const f of aimFields(a))if(f.ref&&!slots.has(f.key))slots.set(f.key,{key:f.key,label:f.label});return [...slots.values()];}
function aimValue(a,slot){return slot?aimFields(a).find(f=>f.key===slot.key)?.ref||null:null;}
function selectedTarget(a){return selected?.aim?aimValue(a,selected.aim.slots[selected.aim.index]):targetOf(a);}
function simple(a){return (!a.targets||Array.isArray(a.targets))&&(!a.body_targets||Array.isArray(a.body_targets));}
function modeKey(a){return JSON.stringify([a.type,a.branch||null,a.action_id||null,a.ability_id||null,a.side||'friendly']);}
function currentActions(){return selected?selected.actions:[];}
function chooseMode(actions){if(busy)return;const positionChosen=!!selected?.positionChosen,targetChosen=!!selected?.targetChosen;if(selected)selected.aim=null;closeBranchChoice();if(actions.length===1&&immediate(actions[0])||positionChosen||targetChosen){advance(actions,positionChosen,targetChosen);return;}selected={actions};paintSelection();}
function branchLabel(a){return a.branch_label||entities()[source(a)]?.choose_one?.find(b=>b.id===a.branch)?.label||a.branch;}
function closeBranchChoice(){const d=$('branch-choice');if(d.open)d.close();$('branch-options').replaceChildren();$('branch-title').textContent='';}
function renderBranchChoice(){
    const groups=selected?.groups;
    const handModes=groups?.some(g=>g[0].type==='use_hand_action');
    if(!groups||(!handModes&&!groups.every(g=>g[0].branch))){closeBranchChoice();return false;}
    const c=entities()[source(groups[0][0])];
    $('branch-choice').classList.toggle('hand-action-choice',!!handModes);
    $('branch-choice').querySelector('.branch-eyebrow').textContent=handModes?'手牌操作':'抉择';
    $('branch-title').textContent=name(c)+(handModes?' · 选择操作':' · 选择效果');
    $('branch-help').textContent=handModes?'选择要执行的操作；点击选项后才会支付费用。':'选择一种效果。需要目标的效果将在选择后高亮目标。';
    $('branch-options').replaceChildren(...groups.map(group=>{
        const a=group[0],b=button('',()=>chooseMode(group));b.className='branch-option';if(a.branch)b.dataset.branch=a.branch;
        b.dataset.actionType=a.type;if(a.action_id)b.dataset.actionId=a.action_id;
        if(artworkFile(c?.card_id)){const img=node('img');img.src='/assets/'+artworkFile(c.card_id);img.alt='';b.append(img);}
        if(handModes){
            const spec=c?.hand_actions?.find(s=>s.id===a.action_id);
            const kind=spec?.kind||a.action_id;
            const title=a.type==='play_card'?'直接出牌':({prepare:'预备',trade:'交易',forge:'锻造'})[kind]||types[a.type]||a.type;
            const cost=a.type==='play_card'?c?.cost:spec?.cost;
            b.append(node('strong',title),node('span',cost?`支付 ${cost.amount} ${cost.payment==='mana'?'费':cost.payment}`:'按当前费用结算','hand-action-cost'));
            const help=a.type==='play_card'?'打出这张牌；随从需继续选择入场位置。':kind==='prepare'?'现在支付预备费用并保留在手中。本回合不能出牌，之后可按减免后的费用使用。':kind==='trade'?'支付交易费用，将此牌换回牌库并抽一张牌。':kind==='forge'?'支付锻造费用，在手中升级此牌。':'执行这张手牌的主动操作。';
            b.append(node('small',help,'hand-action-help'));
        }else {b.classList.add('branch-card');b.replaceChildren(choiceFace({card_id:c.card_id,label:branchLabel(a)},{title:name(c),text:branchLabel(a),sourceCard:c}));b.setAttribute('aria-label',branchLabel(a));}
        return b;
    }));
    if(!$('branch-choice').open)$('branch-choice').showModal();
    return true;
}
function immediate(a){return !targetOf(a)&&a.position==null&&!a.magnetic_target&&simple(a)&&['play_card','use_hero_power','use_location','use_minion_ability','use_interactable','use_hand_action','launch_starship'].includes(a.type);}
function clickEntity(r){
    if(busy||tabletopDrag?.active||!message||message.handoff)return;
    if(selected&&!selected.groups&&!selected.positionChosen){
        const magnetic=currentActions().filter(a=>a.magnetic_target===r);
        if(magnetic.length){advance(magnetic,true);return;}
    }
    if(selected&&!selected.groups&&(selected.positionChosen||!currentActions().some(a=>a.position!=null))){
        const matches=currentActions().filter(a=>selectedTarget(a)===r);
        if(matches.length){advance(matches,selected.positionChosen,true);return;}
    }
    const own=message.observation.players.find(p=>p.id===message.seat);
    if(own.weapon?.ref===r&&(message.actions||[]).some(a=>a.type==='attack'&&a.attacker===own.hero.ref))r=own.hero.ref;
    const available=(message.actions||[]).filter(a=>source(a)===r&&simple(a));
    if(!available.length){
        const c=entities()[r];
        notice(c?.preparation&&!c.preparation.playable?'这张牌已预备，减费已经生效；本回合不能出牌，请等到下个己方回合。':selected?'这不是当前操作的合法目标。请点击高亮目标，或取消选择。':'当前没有可用操作。可悬停查看卡牌。');return;
    }
    notice('');hidePreview();
    const handModes=available.some(a=>a.type==='use_hand_action');
    if(!handModes&&available.length===1&&immediate(available[0])){submit(available[0]);return;}
    const groups=new Map();for(const a of available){const k=modeKey(a);if(!groups.has(k))groups.set(k,[]);groups.get(k).push(a);}
    selected={actions:available,groups:handModes||groups.size>1?[...groups.values()]:null};paintSelection();
}
function advance(actions,positionChosen=selected?.positionChosen,targetChosen=false){
    // Keep the original ordered slots after filtering: even the last unique
    // legal target needs a gesture, and separate bodies may choose the same ref.
    let aim=selected?.aim||{slots:aimSlots(actions),index:0,confirmed:[]};
    if(targetChosen&&aim.index<aim.slots.length){
        const slot=aim.slots[aim.index];aim={...aim,index:aim.index+1,confirmed:[...aim.confirmed,{ref:aimValue(actions[0],slot),label:slot.label}]};
    }
    while(aim.index<aim.slots.length&&actions.every(a=>!aimValue(a,aim.slots[aim.index])))aim={...aim,index:aim.index+1};
    if(actions.length===1&&aim.index>=aim.slots.length&&(actions[0].position==null||positionChosen)){submit(actions[0]);return;}
    selected={actions,positionChosen,aim};paintSelection();
}
function positionButton(owner,index){
    const b=button('+',()=>{
        const actions=currentActions().filter(a=>a.position===index&&(a.side==='enemy'?3-message.seat:message.seat)===owner);
        if(actions.length)advance(actions,true);
    });b.className='position-slot';b.dataset.owner=owner;b.dataset.position=index;
    b.setAttribute('aria-label',`在玩家${owner}战场第${index+1}个位置出牌`);b.hidden=true;return b;
}
function paintSelection(){
    if(!selected&&!busy)releasedCardPose=null;
    clearTargetLine();hidePreview();
    const actions=currentActions();const choosingMode=!!selected?.groups;
    if(selected&&!selected.aim)selected.aim={slots:aimSlots(actions),index:0,confirmed:[]};
    $('interaction-options').replaceChildren();$('cancel-selection').hidden=!selected;
    const branchDialog=renderBranchChoice();
    const positions=!choosingMode&&!selected?.positionChosen&&actions.some(a=>a.position!=null);
    const targets=!choosingMode&&!positions?new Set(actions.map(selectedTarget).filter(Boolean)):new Set();
    document.querySelectorAll('.target-order').forEach(n=>n.remove());
    for(const n of document.querySelectorAll('.card[data-ref]')){
        const r=n.dataset.ref;
        n.classList.toggle('selected-source',!!selected&&actions.some(a=>source(a)===r));
        n.classList.toggle('valid-target',targets.has(r));
        n.classList.toggle('can-act',!selected&&(message.actions||[]).some(a=>source(a)===r&&simple(a)));
        n.classList.toggle('magnetic-host',positions&&actions.some(a=>a.magnetic_target===r));
        const ordinals=(selected?.aim?.confirmed||[]).flatMap((c,i)=>c.ref===r?[i+1]:[]);
        if(ordinals.length)n.append(node('span',ordinals.join(' · '),'target-order'));
        n.setAttribute('aria-pressed',String(!!selected&&actions.some(a=>source(a)===r)));
    }
    for(const b of document.querySelectorAll('.position-slot')){
        const matches=actions.filter(a=>a.position===Number(b.dataset.position)&&(a.side==='enemy'?3-message.seat:message.seat)===Number(b.dataset.owner));
        b.hidden=!positions||!matches.length;
        const magnetic=matches.find(a=>a.magnetic_target);b.classList.toggle('magnetic-position',!!magnetic);b.textContent=magnetic?'↯':'+';
        b.title=magnetic?'磁力合体至 '+name(entities()[magnetic.magnetic_target]):'放置随从';
    }
    if(!selected){
        if(message.matchup){$('interaction-hint').textContent=matchHint();return;}
        const pending=message.observation.pending_choice;
        $('interaction-hint').textContent=message.opponent?.error||botClientError?'托管已暂停，可重试或切换双人手动。':pending?.player_id===message.seat?'请在选择面板完成当前选择。':message.opponent?.mode==='ai'&&message.opponent.can_step?(pending?'电脑正在完成选择…':'电脑正在操作…'):pending?'等待另一位玩家选择，请交接座位。':matchMedia('(pointer:coarse)').matches?'轻点或拖动出牌，长按查看卡牌。':'拖动手牌出牌，拖随从或英雄攻击；也可点击操作。';return;
    }
    const first=actions[0];const label=name(entities()[source(first)]);
    if(choosingMode){
        $('interaction-hint').textContent=branchDialog?`已选 ${label}，请在中央选择操作或效果。`:`已选 ${label}，请选择操作 / 分支。`;
        if(!branchDialog)for(const group of selected.groups){const a=group[0];$('interaction-options').append(button((types[a.type]||a.type)+(a.branch?' · '+branchLabel(a):'')+(a.action_id?' · '+a.action_id:'')+(a.ability_id?' · '+a.ability_id:'')+(a.side?' · '+(a.side==='enemy'?'对方战场':'己方战场'):''),()=>chooseMode(group)));}
    }else if(positions){$('interaction-hint').textContent=`已选 ${label}，点击战场上的「+」选择入场位置。`;}
    else if(targets.size){drawTargetLine();const aim=selected.aim;const progress=aim.slots.length>1?` · ${aim.slots[aim.index].label}（${aim.index+1}/${aim.slots.length}）`:'';$('interaction-hint').textContent=`已选 ${label}${progress}，点击绿色高亮目标${first.type==='attack'?'进行攻击':'施放'}。`;
        // A nullable target is a distinct engine choice, not an automatic default.
        const untargeted=actions.filter(a=>!selectedTarget(a));if(untargeted.length)$('interaction-options').append(button('不选择目标',()=>advance(untargeted,selected.positionChosen,true)));
    }else if(actions.length===1){$('interaction-hint').textContent=`已选 ${label}，点击确认执行。`;$('interaction-options').append(button('确认'+(types[first.type]||'操作'),()=>submit(first)));}
    else{$('interaction-hint').textContent='该操作有额外参数，请选择具体方案。';for(const a of actions)$('interaction-options').append(button(actionLabel(a),()=>submit(a)));}
}
$('cancel-selection').onclick=()=>{selected=null;notice('');paintSelection();};
$('cancel-branch').onclick=()=>{if(!busy){selected=null;notice('');paintSelection();}};
$('branch-choice').addEventListener('cancel',e=>{e.preventDefault();if(!busy){selected=null;paintSelection();}});
document.addEventListener('keydown',e=>{
    const panel=$('choice'),modal=!panel.hidden&&panel.getAttribute('aria-modal')==='true';
    if(e.key==='Tab'&&modal){
        const controls=[...panel.querySelectorAll('button:not(:disabled),input:not(:disabled)')].filter(n=>n.getClientRects().length);
        if(controls.length){const first=controls[0],last=controls.at(-1);if(!panel.contains(document.activeElement)||e.shiftKey&&document.activeElement===first||!e.shiftKey&&document.activeElement===last){e.preventDefault();(e.shiftKey?last:first).focus({preventScroll:true});}}
    }
    if(e.key==='Escape'&&modal&&!busy){
        const hide=panel.querySelector('.choice-hide,.assembly-hide');if(hide){e.preventDefault();hide.click();return;}
    }
    if(e.key==='Escape'&&message&&!message.handoff){cancelTabletopDrag();selected=null;paintSelection();}
});

// Pointer gestures only select from this revision's player-projected actions.
// The server still owns costs, zones, placement, targeting and all outcomes.
function draggableActions(ref){
    return (message?.actions||[]).filter(a=>source(a)===ref&&simple(a)&&
        ['play_card','use_hand_action','attack','use_hero_power','use_location','use_minion_ability'].includes(a.type));
}
function handActionLabel(c,a){
    const spec=c.hand_actions?.find(s=>s.id===a.action_id),kind=spec?.kind||a.action_id;
    const title=({prepare:'预备',trade:'交易',forge:'锻造'})[kind]||'手牌操作';
    return title+(spec?.cost?` · ${spec.cost.amount}${spec.cost.payment==='mana'?'费':''}`:'');
}
function insideDrop(e,r,padding=0){return e.clientX>=r.left-padding&&e.clientX<=r.right+padding&&e.clientY>=r.top-padding&&e.clientY<=r.bottom+padding;}
function tabletopDrop(e,d){
    const hand=d.card.zone==='hand',plays=d.actions.filter(a=>a.type==='play_card');
    const deck=document.querySelector('.friendly .deck-pile');
    if(hand&&deck&&insideDrop(e,deck.getBoundingClientRect(),16)){
        const actions=d.actions.filter(a=>a.type==='use_hand_action');
        if(actions.length)return {kind:'deck',actions,element:deck,label:[...new Set(actions.map(a=>handActionLabel(d.card,a)))].join(' / ')};
        return null;
    }
    const target=document.elementFromPoint(e.clientX,e.clientY)?.closest('#players .card[data-ref]');
    if(target){
        const magnetic=plays.filter(a=>a.magnetic_target===target.dataset.ref);
        if(magnetic.length)return {kind:'magnetic',actions:magnetic,element:target,positionChosen:true,label:'松手磁力合体'};
        const actions=d.actions.filter(a=>targetOf(a)===target.dataset.ref&&a.position==null);
        if(actions.length)return {kind:'target',actions,element:target,targetChosen:true,label:actions[0].type==='attack'?'松手攻击':'松手选择目标'};
    }
    for(const board of document.querySelectorAll('#players .battle-row')){
        const r=board.getBoundingClientRect();if(!insideDrop(e,r,8))continue;
        const owner=Number(board.closest('.player').dataset.playerId);
        const placements=plays.filter(a=>a.position!=null&&(a.side==='enemy'?3-message.seat:message.seat)===owner);
        if(placements.length){
            const cards=[...board.querySelectorAll('.card[data-ref]')].map(n=>n.getBoundingClientRect());
            const index=cards.filter(b=>e.clientX>b.left+b.width/2).length;
            const actions=placements.filter(a=>a.position===index);
            if(actions.length){
                const left=cards[index-1],right=cards[index];
                const x=left&&right?(left.right+right.left)/2:left?left.right+12:right?right.left-12:r.left+r.width/2;
                return {kind:'position',actions,element:board,positionChosen:true,x,y:r.top+r.height/2,label:actions.some(a=>a.magnetic_target)?'松手磁力合体':'松手放置随从'};
            }
        }
        if(owner===message.seat){
            const actions=plays.filter(a=>a.position==null);
            if(actions.length)return {kind:'play',actions,element:board,label:actions.some(a=>targetOf(a))?'松手后选择效果或目标':'松手出牌'};
        }
    }
    return null;
}
function clearDropHighlights(){
    document.querySelectorAll('.drop-ready,.drop-hover,.drag-source').forEach(n=>n.classList.remove('drop-ready','drop-hover','drag-source'));
    $('battle-table')?.classList.remove('pointer-dragging');
}
function paintDragPointer(e,d){
    if(tabletopDrag!==d||!d.active)return;
    const base=$('battle-table').getBoundingClientRect();
    if(d.ghost){d.ghost.style.left=`${e.clientX-base.left-d.width/2}px`;d.ghost.style.top=`${e.clientY-base.top-d.height*.62}px`;}
    document.querySelectorAll('.drop-hover').forEach(n=>n.classList.remove('drop-hover'));
    const drop=tabletopDrop(e,d);d.drop=drop;
    d.ghost?.classList.toggle('drop-valid',!!drop);drop?.element.classList.add('drop-hover');
    d.hint.textContent=drop?.label||(d.card.zone==='hand'?'拖到战场或目标 · 右键取消':'拖向绿色高亮目标 · 右键取消');
    d.hint.style.left=`${Math.max(12,Math.min(base.width-220,e.clientX-base.left+18))}px`;
    d.hint.style.top=`${Math.max(12,e.clientY-base.top-30)}px`;
    d.marker.hidden=drop?.kind!=='position';
    if(drop?.kind==='position'){d.marker.style.left=`${drop.x-base.left}px`;d.marker.style.top=`${drop.y-base.top}px`;}
    if(d.actions.some(a=>targetOf(a)&&a.position==null))drawTargetLine(e,{actions:d.actions});
}
function beginTabletopDrag(e,d){
    const initial=d.element.getBoundingClientRect();d.visualScale=Math.max(1.08,Math.min(1.6,initial.height/d.element.offsetHeight));releasedCardPose=null;
    d.active=true;selected=null;closeBranchChoice();hidePreview();clearTargetLine();stopBotTimer();
    document.querySelectorAll('.selected-source,.valid-target').forEach(n=>n.classList.remove('selected-source','valid-target'));
    d.element.classList.add('drag-source','selected-source');
    d.element.setPointerCapture?.(d.pointerId);
    $('battle-table').classList.add('pointer-dragging');
    const targets=new Set([...d.actions.filter(a=>a.position==null).map(targetOf),...d.actions.map(a=>a.magnetic_target)].filter(Boolean));
    for(const n of document.querySelectorAll('#players .card[data-ref]'))n.classList.toggle('valid-target',targets.has(n.dataset.ref));
    if(d.card.zone==='hand'){
        d.width=d.element.offsetWidth;d.height=d.element.offsetHeight;
        d.ghost=node('div',null,'drag-ghost hand');
        const face=d.element.cloneNode(true);face.removeAttribute('data-ref');face.removeAttribute('id');face.removeAttribute('aria-label');face.tabIndex=-1;face.disabled=true;
        face.classList.remove('drag-source','selected-source','can-act');d.ghost.append(face);d.ghost.setAttribute('aria-hidden','true');
        d.ghost.style.width=`${d.width}px`;d.ghost.style.height=`${d.height}px`;d.ghost.style.transform=`rotate(-2deg) scale(${d.visualScale})`;$('fx-layer').append(d.ghost);
        if(d.actions.some(a=>a.type==='use_hand_action'))document.querySelector('.friendly .deck-pile')?.classList.add('drop-ready');
        for(const board of document.querySelectorAll('#players .battle-row')){
            const owner=Number(board.closest('.player').dataset.playerId);
            if(d.actions.some(a=>a.type==='play_card'&&(a.side==='enemy'?3-message.seat:message.seat)===owner))board.classList.add('drop-ready');
        }
    }
    d.marker=node('div',null,'drop-position-marker');d.marker.hidden=true;
    d.hint=node('div',null,'drag-hint');d.hint.setAttribute('role','status');$('fx-layer').append(d.marker,d.hint);
    $('interaction-hint').textContent=d.card.zone==='hand'?'拖向战场出牌；有预备、交易或锻造的卡牌可拖向己方牌库。':'拖向高亮目标，松手执行；右键或 Esc 取消。';
    paintDragPointer(e,d);
}
function cancelTabletopDrag(repaint=true,returnCard=true){
    const d=tabletopDrag;if(!d)return;
    tabletopDrag=null;cancelAnimationFrame(d.raf);
    if(d.element.hasPointerCapture?.(d.pointerId))d.element.releasePointerCapture(d.pointerId);
    clearDropHighlights();d.marker?.remove();d.hint?.remove();clearTargetLine();
    if(d.active){
        dragClickUntil=performance.now()+350;dragClickRef=d.card.ref;
        if(d.ghost&&returnCard&&d.element.isConnected){
            const to=d.element.getBoundingClientRect(),from=d.ghost.getBoundingClientRect();
            void animateElement(d.ghost,[{transform:`rotate(-2deg) scale(${d.visualScale})`,opacity:1},{transform:`translate(${to.left-from.left}px,${to.top-from.top}px) scale(1)`,opacity:.2}],{duration:160}).finally(()=>d.ghost.remove());
        }else d.ghost?.remove();
        if(repaint&&message&&!message.handoff&&!busy){selected=null;paintSelection();scheduleBot();}
    }
}
function finishTabletopDrop(e){
    const d=tabletopDrag;if(!d||d.pointerId!==e.pointerId)return;
    if(!d.active){cancelTabletopDrag(false);return;}
    e.preventDefault();const drop=tabletopDrop(e,d),fresh=d.revision===message?.revision;
    if(drop&&fresh&&d.ghost){const r=d.ghost.getBoundingClientRect(),base=$('fx-layer').getBoundingClientRect();releasedCardPose={ref:d.card.ref,revision:d.revision,x:r.left+r.width/2-base.left,y:r.top+r.height/2-base.top,width:r.width,height:r.height};}
    cancelTabletopDrag(false,!drop||!fresh);
    if(!drop||!fresh){selected=null;paintSelection();scheduleBot();return;}
    notice('');
    const groups=new Map();for(const a of drop.actions){const key=modeKey(a);if(!groups.has(key))groups.set(key,[]);groups.get(key).push(a);}
    if(groups.size>1){
        selected={actions:drop.actions,groups:[...groups.values()],positionChosen:!!drop.positionChosen,targetChosen:!!drop.targetChosen};paintSelection();
    }else advance(drop.actions,!!drop.positionChosen,!!drop.targetChosen);
}
document.addEventListener('pointerdown',e=>{
    if(e.button!==0||e.isPrimary===false||busy||!message||message.handoff||tabletopDrag)return;
    const element=e.target.closest('#players .card[data-ref]');if(!element)return;
    // A click on a target in an existing selection retains its click semantics.
    if(selected&&currentActions().some(a=>selectedTarget(a)===element.dataset.ref||a.magnetic_target===element.dataset.ref))return;
    const actions=draggableActions(element.dataset.ref);if(!actions.length)return;
    const card=entities()[element.dataset.ref];if(!card)return;
    tabletopDrag={pointerId:e.pointerId,startX:e.clientX,startY:e.clientY,element,card,actions,revision:message.revision,active:false};
});
document.addEventListener('pointermove',e=>{
    const d=tabletopDrag;if(!d||d.pointerId!==e.pointerId)return;
    if(!d.active&&Math.hypot(e.clientX-d.startX,e.clientY-d.startY)<7)return;
    e.preventDefault();if(!d.active)beginTabletopDrag(e,d);
    cancelAnimationFrame(d.raf);d.raf=requestAnimationFrame(()=>paintDragPointer(e,d));
},{passive:false});
document.addEventListener('pointerup',finishTabletopDrop);
document.addEventListener('pointercancel',()=>cancelTabletopDrag());
document.addEventListener('lostpointercapture',e=>{if(tabletopDrag?.active&&tabletopDrag.pointerId===e.pointerId)cancelTabletopDrag();});
document.addEventListener('click',e=>{if(e.detail&&performance.now()<dragClickUntil&&e.target.closest('#players .card[data-ref]')?.dataset.ref===dragClickRef){e.preventDefault();e.stopImmediatePropagation();}},true);
document.addEventListener('contextmenu',e=>{if(tabletopDrag?.active){e.preventDefault();cancelTabletopDrag();}},true);
window.addEventListener('blur',()=>cancelTabletopDrag());
document.addEventListener('visibilitychange',()=>{if(document.hidden)cancelTabletopDrag();});

// Test automation reads the same seat-limited view as the tabletop.
window.render_game_to_text=()=>{
    if(!message||message.handoff)return JSON.stringify({mode:message?.handoff?'handoff':'welcome'});
    const o=message.observation;
    const visibleCard=c=>c&&({name:name(c),ref:c.ref,kind:c.kind,cost:c.cost?.amount,attack:c.attack,health:c.health,armor:c.armor,keywords:c.keywords,durability:c.durability,location:c.location,dormancy:c.dormancy,preparation:c.preparation,imbue_level:powerImbue(c)?.level,text:cardText(c)});
    return JSON.stringify({mode:'battle',seat:message.seat,turn:o.turn,active_player:o.active_player,status:o.status,
        players:o.players.map(p=>({id:p.id,mana:p.mana,max_mana:p.max_mana,deck_count:p.deck_count,imbue:p.imbue,hero:visibleCard(p.hero),hero_power:visibleCard(p.hero_power),board:p.board.map(visibleCard),hand:p.hand.map(c=>c.card_id?visibleCard(c):{hidden:true})})),
        pending_choice:o.pending_choice,choice_selection:choiceSelection&&{refs:[...choiceSelection.refs],hidden:choiceSelection.hidden},assembly:assemblyView(),interaction:$('interaction-hint').textContent,selection:selected&&{source:source(selected.actions[0]),target_step:selected.aim?.index||0,target_total:selected.aim?.slots.length||0,confirmed:selected.aim?.confirmed.map(c=>c.ref)||[]},drag:tabletopDrag?.active?{source:tabletopDrag.card.ref,drop:tabletopDrag.drop?.kind||null}:null,branch_choice:{open:$('branch-choice').open,options:[...$('branch-options').children].map(n=>({id:n.dataset.branch,label:n.textContent}))},mana_enabled:message.test_controls?.mana_enabled,
        card_lab:{open:$('card-lab').open,hand_enabled:message.test_controls?.hand_enabled,query:$('card-search').value,results:$('card-lab-count').textContent,feedback:$('card-lab-feedback').textContent},
        opponent:message.opponent&&{mode:message.opponent.mode,seat:message.opponent.seat,can_step:message.opponent.can_step,error:message.opponent.error,paused:botPaused},
        presentation:{phase:document.body.dataset.presentationPhase||'idle',effects:[...document.querySelectorAll('#fx-layer [data-fx-kind]')].map(n=>({kind:n.dataset.fxKind,ref:n.dataset.fxRef||null,amount:n.dataset.fxAmount?Number(n.dataset.fxAmount):null}))},diagnostic_open:$('diagnostics').open,error:$('error').textContent});
};
// Deterministic presentation hook; rules remain driven solely by server replies.
window.advanceTime=async()=>{for(const animation of [...runningAnimations])animation.finish();await Promise.resolve();};

function hidePreview(){
    clearTimeout(previewTimer);previewTimer=null;
    if($('card-preview')){$('card-preview').hidden=true;$('card-preview').replaceChildren();}
}
function schedulePreview(c,anchor,touch=false){
    hidePreview();
    // Hand cards enlarge in their own fan instead of creating a second card.
    if(!touch&&anchor.closest('#players .hand'))return;
    if(busy||selected||tabletopDrag?.active||!c.card_id)return;
    previewTimer=setTimeout(()=>{
        const panel=$('card-preview');
        if(!panel||!anchor.isConnected||!message||message.handoff||busy||selected||tabletopDrag?.active)return;
        const clone=anchor.cloneNode(true);clone.removeAttribute('data-ref');clone.removeAttribute('aria-pressed');
        clone.className='card preview-card';clone.tabIndex=-1;clone.disabled=false;
        panel.replaceChildren(clone);panel.hidden=false;
        if(touch){
            // Once inspection starts, lifting or moving a finger must not play the card.
            cancelTabletopDrag(false);dragClickRef=c.ref;dragClickUntil=Infinity;
        }
        const rect=anchor.getBoundingClientRect(),size=panel.getBoundingClientRect();
        const preferred=rect.left>innerWidth/2?rect.left-size.width-18:rect.right+18;
        panel.style.left=`${Math.max(8,Math.min(innerWidth-size.width-8,preferred))}px`;
        panel.style.top=`${Math.max(56,Math.min(innerHeight-size.height-8,rect.top-size.height/3))}px`;
    },touch?420:280);
}
function releaseTouchPreview(e){
    if(e.pointerType!=='touch')return;
    if(dragClickUntil===Infinity)dragClickUntil=performance.now()+400;
    hidePreview();
}
document.addEventListener('pointerup',releaseTouchPreview,true);
document.addEventListener('pointercancel',releaseTouchPreview,true);
function clearTargetLine(){if($('target-line')){$('target-line').setAttribute('hidden','');$('target-line').replaceChildren();}}
function drawTargetLine(pointer,selection=selected){
    const svg=$('target-line');
    if(!svg||!selection||selection.groups||!document.querySelector('.valid-target'))return;
    const origin=document.querySelector('.selected-source');if(!origin)return;
    const r=origin.getBoundingClientRect();
    // A hidden SVG has no layout until shown.
    svg.removeAttribute('hidden');
    const b=svg.getBoundingClientRect();
    const start={x:r.left+r.width/2-b.left,y:r.top+r.height/2-b.top};
    const target=pointer||{clientX:r.left+r.width/2,clientY:r.top-65};
    const end={x:Math.max(0,Math.min(b.width,target.clientX-b.left)),y:Math.max(0,Math.min(b.height,target.clientY-b.top))};
    svg.setAttribute('viewBox',`0 0 ${b.width} ${b.height}`);
    const ns='http://www.w3.org/2000/svg';
    const path=document.createElementNS(ns,'path');path.setAttribute('class','aim-line');
    path.setAttribute('d',`M ${start.x} ${start.y} Q ${start.x} ${(start.y+end.y)/2} ${end.x} ${end.y}`);
    path.setAttribute('fill','none');path.setAttribute('stroke','#dd3d30');path.setAttribute('stroke-width','7');
    const angle=Math.atan2(end.y-start.y,end.x-start.x),len=20;
    const head=document.createElementNS(ns,'path');head.setAttribute('fill','#f44734');
    head.setAttribute('d',`M ${end.x} ${end.y} L ${end.x-len*Math.cos(angle-.45)} ${end.y-len*Math.sin(angle-.45)} L ${end.x-len*Math.cos(angle+.45)} ${end.y-len*Math.sin(angle+.45)} Z`);
    svg.replaceChildren(path,head);
}
document.addEventListener('pointermove',e=>{
    if(selected&&!busy&&!tabletopDrag?.active)drawTargetLine(e);
});
document.addEventListener('contextmenu',e=>{
    if(selected&&e.target.closest('#battle-table')){e.preventDefault();selected=null;paintSelection();notice('');}
});
window.addEventListener('resize',()=>{releasedCardPose=null;cancelTabletopDrag();hidePreview();clearTargetLine();if(busy)clearEffects();});
document.addEventListener('visibilitychange',()=>{if(document.hidden&&busy)clearEffects();});
function clearEffects(){
    presentationEpoch++;
    for(const animation of runningAnimations)animation.cancel();runningAnimations.clear();
    $('fx-layer')?.replaceChildren();
}
const motionPreference=window.matchMedia('(prefers-reduced-motion: reduce)');
motionPreference.addEventListener('change',()=>{if(motionPreference.matches)clearEffects();});
function reducedMotion(){return motionPreference.matches;}
function animateElement(el,keyframes,options={}){
    if(!el||reducedMotion()||!el.animate)return Promise.resolve();
    const animation=el.animate(keyframes,{duration:280,easing:'ease-out',...options});
    runningAnimations.add(animation);
    return animation.finished.catch(()=>{}).finally(()=>runningAnimations.delete(animation));
}
function visualFace(el){
    const face=el.cloneNode(true);
    for(const n of [face,...face.querySelectorAll('[id],[data-ref],[data-fx-ref]')]){n.removeAttribute('id');n.removeAttribute('data-ref');n.removeAttribute('data-fx-ref');}
    face.querySelectorAll('.target-order').forEach(n=>n.remove());face.classList.remove('can-act','selected-source','valid-target','drag-source','magnetic-host');
    face.removeAttribute('aria-label');face.removeAttribute('aria-pressed');face.tabIndex=-1;face.disabled=true;
    face.style.visibility='';face.style.transform='';face.style.translate='';face.style.opacity='1';return face;
}
function capturePresentation(){
    const base=$('fx-layer').getBoundingClientRect(),cards={},decks={},hands={},boards={};
    const point=el=>{const r=el.getBoundingClientRect();return {el,x:r.left+r.width/2-base.left,y:r.top+r.height/2-base.top,width:r.width,height:r.height};};
    for(const el of document.querySelectorAll('#players .card[data-ref],#players .card-back[data-ref]')){
        const back=el.classList.contains('card-back'),p=point(el);p.ref=el.dataset.ref;p.owner=Number(el.closest('.player').dataset.playerId);
        p.zone=back?'hand':el.dataset.zone;p.back=back;p.face=visualFace(el);p.naturalWidth=el.offsetWidth;p.naturalHeight=el.offsetHeight;cards[p.ref]=p;
    }
    for(const section of document.querySelectorAll('#players .player')){
        const id=Number(section.dataset.playerId);decks[id]=point(section.querySelector('.deck-pile'));
        hands[id]=point(section.querySelector('.hand,.opponent-hand'));boards[id]=point(section.querySelector('.battle-row'));
    }
    const frozen=[...document.querySelectorAll('#players .entity-wrap,#players .hand,#players .card')].map(el=>{
        const css=getComputedStyle(el);return {el,transform:css.transform,translate:css.translate,zIndex:css.zIndex};
    });
    return {cards,decks,hands,boards,frozen,entities:entities(),observation:message.observation,epoch:presentationEpoch,
        fx:{moved:new Set(),healthSeen:new Set(),deadSeen:new Set(),deathTasks:[]}};
}
function recentEvents(before,data){return (data.events||[]).filter(e=>e.sequence>before.observation.event_cursor);}
function motionCurrent(before){return before.epoch===presentationEpoch&&!reducedMotion();}
function setFx(el,kind,ref,amount){el.dataset.fxKind=kind;if(ref)el.dataset.fxRef=ref;if(amount!=null)el.dataset.fxAmount=amount;return el;}
function cardGhost(point,kind,ref,backOnly=false){
    const ghost=node('div',null,'fx-card '+(point.zone==='board'?'battle-row':point.zone==='hero'?'hero-slot':'hand'));
    ghost.setAttribute('aria-hidden','true');setFx(ghost,kind,ref);
    const w=point.naturalWidth||point.width||80,h=point.naturalHeight||point.height||112;
    Object.assign(ghost.style,{left:`${point.x-w/2}px`,top:`${point.y-h/2}px`,width:`${w}px`,height:`${h}px`});
    if(!backOnly&&point.face)ghost.append(visualFace(point.face));
    const back=node('div',null,'fx-card-back');ghost.append(back);ghost.classList.toggle('back-only',backOnly||point.back);$('fx-layer').append(ghost);
    return {ghost,w,h};
}
async function flyCard(before,face,from,to,kind,{flip=false,reveal=false,ref=face.ref,delay=0,fade=false}={}){
    if(!motionCurrent(before)||!from||!to)return;
    const {ghost,w,h}=cardGhost({...face,x:from.x,y:from.y},kind,ref,face.back);
    const start=Math.min(from.width/w,from.height/h),end=Math.min(to.width/w,to.height/h);
    const transform=(x,y,s,turn=0)=>`translate(${x}px,${y}px) scale(${s}) rotateY(${turn}deg)`;
    try{await animateElement(ghost,[
        {transform:transform(0,0,start,reveal?180:0),opacity:.85},
        {transform:transform((to.x-from.x)*.6,(to.y-from.y)*.6-15,(start+end)/2,(flip||reveal)?90:0),opacity:1,offset:.55},
        {transform:transform(to.x-from.x,to.y-from.y,end,flip&&!face.back?180:0),opacity:fade?0:1}
    ],{duration:230,delay,easing:'cubic-bezier(.25,.7,.2,1)',fill:'forwards'});}finally{ghost.remove();}
}
function waitingCard(before,a){
    const from=before.cards[source(a)];if(!before.release||!from||reducedMotion())return null;
    const pose=before.release,{ghost}=cardGhost({...from,...pose},'waiting',from.ref,from.back);
    const scale=Math.min(pose.width/(from.naturalWidth||from.width),pose.height/(from.naturalHeight||from.height));ghost.style.transform=`scale(${scale})`;
    ghost.append(node('span','结算中','fx-wait-label'));const opacity=from.el.style.opacity;from.el.style.opacity='.18';
    let done=false;return ()=>{if(done)return;done=true;ghost.remove();from.el.style.opacity=opacity;};
}
async function presentReply(before,data,a,trace){
    const moving=motionCurrent(before),players=$('players'),previousVisibility=players.style.visibility;
    let snapshot;
    if(moving){
        snapshot=node('div',null,'fx-previous-players');snapshot.setAttribute('aria-hidden','true');
        for(const row of before.frozen){row.el.style.transform=row.transform;row.el.style.translate=row.translate;row.el.style.zIndex=row.zIndex;}
        snapshot.append(...players.childNodes);
        for(const n of snapshot.querySelectorAll('[data-ref]')){n.dataset.fxRef=n.dataset.ref;n.removeAttribute('data-ref');n.onclick=null;}
        snapshot.querySelectorAll('.target-order').forEach(n=>n.remove());
        snapshot.querySelectorAll('.selected-source,.valid-target').forEach(n=>n.classList.remove('selected-source','valid-target'));
        players.style.visibility='hidden';$('fx-layer').append(snapshot);document.body.dataset.presentationPhase='intent';
    }
    try{
        perfLog.stage(trace,'render_ms',()=>render(data));
        if(!moving)return;
        const after=capturePresentation();before.after=after;
        await perfLog.stage(trace,'intent_ms',()=>animateIntent(a,before,data,after));
        snapshot.remove();players.style.visibility=previousVisibility;document.body.dataset.presentationPhase='outcome';
        if(motionCurrent(before))await perfLog.stage(trace,'outcome_ms',()=>animateOutcome(before,data,a,after));
    }finally{snapshot?.remove();players.style.visibility=previousVisibility;document.body.dataset.presentationPhase=busy?'request':'idle';}
}
function actionPresentation(a,before,data){
    const events=recentEvents(before,data),commit=events.find(e=>e.kind==='card_committed'),hand=events.find(e=>['card_prepared','card_forged','card_traded'].includes(e.kind));
    if(hand&&(a?.type==='use_hand_action'||(!a&&!commit)))return {kind:'hand',operation:({card_prepared:'prepare',card_forged:'forge',card_traded:'trade'})[hand.kind],
        ref:a?.type==='use_hand_action'?a.card:(hand.target?.ref||hand.source?.ref||events.find(e=>e.kind==='trade_started')?.source?.ref),player:hand.player_id};
    if(a?.type==='play_card'||commit)return {kind:'play',ref:a?.card||commit?.source?.ref,player:a?before.observation.active_player:commit.player_id,
        cardId:commit?.source?.card_id,targets:a?[...new Set(aimFields(a).map(f=>f.ref).filter(Boolean))]:[...new Set(events.filter(e=>['spell_cast_started','damage_dealt','healed'].includes(e.kind)).map(e=>e.target?.ref).filter(Boolean))],magnetic:a?.magnetic_target};
    const power=events.find(e=>['hero_power_started','hero_power_trigger_started','minion_ability_started'].includes(e.kind));
    return {kind:'ability',ref:source(a||{})||power?.source?.ref||(before.observation.pending_choice?.purpose!=='mulligan'?before.observation.pending_choice?.source?.ref:null),player:power?.player_id,
        targets:a?[...new Set(aimFields(a).map(f=>f.ref).filter(Boolean))]:[...new Set(events.filter(e=>['damage_dealt','healed'].includes(e.kind)).map(e=>e.target?.ref).filter(Boolean))]};
}
function healthFeedback(before,events){
    if(!motionCurrent(before))return;
    const groups=new Map();
    for(const e of events){
        if(before.fx.healthSeen.has(e.sequence))continue;
        before.fx.healthSeen.add(e.sequence);
        const ref=e.target?.ref,at=before.cards[ref]||before.after?.cards[ref];if(!at)continue;
        if(e.kind==='shield_lost'){
            at.el.querySelector('.divine-bubble')?.remove();const ring=setFx(effectNode('fx-shield-break',at),'shield-break',ref);
            void animateElement(ring,[{transform:'translate(-50%,-50%) scale(.75)',opacity:1},{transform:'translate(-50%,-50%) scale(1.5) rotate(25deg)',opacity:0}],{duration:280}).finally(()=>ring.remove());
        }
        const kind=({damage_dealt:'damage',health_lost:'health-loss',healed:'heal',armor_gained:'armor'})[e.kind];
        if(!kind||!(e.amount>0))continue;
        const key=ref+':'+kind;if(!groups.has(key))groups.set(key,{ref,at,kind,amount:0});groups.get(key).amount+=e.amount;
    }
    const offsets=new Map();
    for(const {ref,at,kind,amount} of groups.values()){
        const offset=offsets.get(ref)||0;offsets.set(ref,offset+1);
        const number=setFx(effectNode('fx-number'+(kind==='heal'?' healing':kind==='armor'?' armor':''),{x:at.x+offset*12,y:at.y-offset*20},(kind==='damage'||kind==='health-loss'?'-':'+')+amount),kind,ref,amount);
        void animateElement(number,[{transform:'translate(-50%,-25%) scale(.6)',opacity:0},{transform:'translate(-50%,-60%) scale(1.15)',opacity:1,offset:.2},{transform:'translate(-50%,-130%) scale(1)',opacity:0}],{duration:590}).finally(()=>number.remove());
    }
}
async function deathFeedback(before,events){
    if(!motionCurrent(before))return;
    await Promise.all(events.filter(e=>e.kind==='minion_died'||e.kind==='location_destroyed'||e.kind==='weapon_destroyed').map(async e=>{
        const ref=e.target?.ref||e.source?.ref,at=before.cards[ref];if(!at||before.fx.deadSeen.has(ref))return;
        before.fx.deadSeen.add(ref);const burst=setFx(effectNode('fx-death-burst',at),'death',ref);
        try{await Promise.all([
            animateElement(at.el,[{filter:'brightness(1.7)',opacity:1},{filter:'grayscale(1) brightness(.3)',transform:'translateY(12px) scale(.7)',opacity:0}],{duration:190,fill:'forwards'}),
            animateElement(burst,[{transform:'translate(-50%,-50%) scale(.3)',opacity:.9},{transform:'translate(-50%,-50%) scale(1.4)',opacity:0}],{duration:230})
        ]);}finally{at.el.style.visibility='hidden';burst.remove();}
    }));
}
function effectNode(cls,point,text){
    if(!$('fx-layer'))return null;
    const el=node('span',text,cls);el.style.left=`${point.x}px`;el.style.top=`${point.y}px`;
    if(cls==='fx-turn-banner'){el.style.left='50%';el.style.top='43%';}
    $('fx-layer').append(el);return el;
}
function completedAttacks(before,data){
    return (data.events||[]).filter(e=>e.sequence>before.observation.event_cursor&&e.kind==='attack_finished'&&e.source?.ref&&e.target?.ref).sort((a,b)=>a.sequence-b.sequence);
}
async function animateAttack(from,to,{before,onImpact=()=>{},dies=false}={}){
    if(!from||!to||!from.el.isConnected||!to.el.isConnected||reducedMotion()){onImpact();return;}
    const distance=Math.hypot(to.x-from.x,to.y-from.y);if(distance<1)return;
    const ux=(to.x-from.x)/distance,uy=(to.y-from.y)/distance;
    const travel=Math.max(0,distance-Math.min(32,(from.height+to.height)*.18)),dx=ux*travel,dy=uy*travel;
    const ghost=setFx(node('div',null,'fx-attacker '+(from.el.dataset.kind==='hero'?'hero-slot':'battle-row')),'attack',from.ref);
    const clone=from.el.cloneNode(true);clone.removeAttribute('data-ref');clone.removeAttribute('id');clone.removeAttribute('aria-label');
    clone.classList.remove('can-act','selected-source','valid-target');clone.tabIndex=-1;clone.disabled=true;
    ghost.setAttribute('aria-hidden','true');ghost.dataset.attackPhase='windup';ghost.append(clone);
    Object.assign(ghost.style,{left:`${from.x-from.width/2}px`,top:`${from.y-from.height/2}px`,width:`${from.width}px`,height:`${from.height}px`});
    $('fx-layer').append(ghost);
    const trail=effectNode('fx-attack-trail',from),angle=Math.atan2(uy,ux)*180/Math.PI;
    trail.style.width=`${travel}px`;trail.style.transform=`translateY(-50%) rotate(${angle}deg)`;
    const visibility=from.el.style.visibility;from.el.style.visibility='hidden';
    const home='translate(0,0) scale(1)',windup=`translate(${-ux*11}px,${-uy*11}px) scale(1.1)`,contact=`translate(${dx}px,${dy}px) scale(1.06)`;
    let impact;
    try{
        await animateElement(ghost,[{transform:home},{transform:windup}],{duration:85,easing:'ease-out',fill:'forwards'});
        if(before&&!motionCurrent(before))return;
        ghost.dataset.attackPhase='lunge';
        await Promise.all([
            animateElement(ghost,[{transform:windup},{transform:contact}],{duration:110,easing:'cubic-bezier(.6,0,1,.45)',fill:'forwards'}),
            animateElement(trail,[{opacity:0},{opacity:.85,offset:.6},{opacity:.25}],{duration:110,fill:'forwards'})
        ]);
        if(before&&!motionCurrent(before))return;
        ghost.dataset.attackPhase='impact';impact=effectNode('fx-impact',to);
        if(dies)before?.fx.deadSeen.add(from.ref);onImpact();
        const hit=Promise.all([
            animateElement(impact,[{transform:'translate(-50%,-50%) scale(.25)',opacity:0},{transform:'translate(-50%,-50%) scale(1.12)',opacity:1,offset:.25},{transform:'translate(-50%,-50%) scale(1.45)',opacity:0}],{duration:185}),
            animateElement(to.el,[{transform:'translate(0,0)',filter:'brightness(1)'},{transform:`translate(${ux*8}px,${uy*8}px) rotate(3deg)`,filter:'brightness(1.7)',offset:.3},{transform:'translate(0,0)',filter:'brightness(1)'}],{duration:165}),
            animateElement(trail,[{opacity:.25},{opacity:0}],{duration:100,fill:'forwards'})
        ]);
        await animateElement(ghost,[{transform:contact,filter:'brightness(1.2)'},{transform:contact,filter:'brightness(1)'}],{duration:35,fill:'forwards'});
        if(before&&!motionCurrent(before))return;
        if(dies){
            ghost.dataset.attackPhase='death';setFx(ghost,'death',from.ref);
            await animateElement(ghost,[{transform:contact,opacity:1},{transform:`translate(${dx}px,${dy+14}px) scale(.55)`,filter:'grayscale(1)',opacity:0}],{duration:160,fill:'forwards'});return;
        }
        ghost.dataset.attackPhase='return';
        await Promise.all([hit,animateElement(ghost,[{transform:contact},{transform:'translate(0,0) scale(.97)',offset:.85},{transform:home}],{duration:150,easing:'ease-out',fill:'forwards'})]);
    }finally{
        from.el.style.visibility=dies?'hidden':visibility;ghost.remove();trail?.remove();impact?.remove();
    }
}
async function animateIntent(a,before,data,after){
    if(!motionCurrent(before))return;
    const events=recentEvents(before,data),descriptor=actionPresentation(a,before,data);before.fx.action=descriptor;
    let origin=before.cards[descriptor.ref];
    if(descriptor.kind==='hand'){
        const deck=before.decks[descriptor.player],from=origin||{...before.hands[descriptor.player],width:deck?.width||70,height:deck?.height||100,back:true,zone:'hand'};
        if(deck){
            if(origin)origin.el.style.visibility='hidden';
            await flyCard(before,from,before.release||from,deck,descriptor.operation+'-out',{flip:!from.back,ref:descriptor.ref});
            if(motionCurrent(before)){
                const glow=setFx(effectNode('fx-deck-glow '+descriptor.operation,deck,({prepare:'预备',forge:'锻造',trade:'交易'})[descriptor.operation]),descriptor.operation,descriptor.ref);
                void animateElement(glow,[{opacity:0,transform:'translate(-50%,-50%) scale(.75)'},{opacity:1,offset:.25},{opacity:0,transform:'translate(-50%,-50%) scale(1.3)'}],{duration:280}).finally(()=>glow.remove());
            }
        }
    }else if(descriptor.kind==='play'){
        const player=descriptor.player,stage=before.boards[player];
        const destination=after.cards[descriptor.magnetic||descriptor.ref]||{...stage,width:95,height:130};
        if(origin){
            let face=origin;
            const disclosed=after.entities[descriptor.ref];
            if(origin.back&&(disclosed?.card_id||descriptor.cardId)){
                const proxy={...(disclosed||{}),card_id:disclosed?.card_id||descriptor.cardId,ref:'cosmetic',kind:disclosed?.kind||'spell',zone:'hand'};
                face={...origin,face:visualFace(card(proxy).querySelector('.card')),back:false};
            }
            origin.el.style.visibility='hidden';
            await flyCard(before,face,before.release||origin,destination,descriptor.magnetic?'magnetic':'play',{fade:!!after.cards[descriptor.ref],ref:descriptor.ref});
            before.fx.moved.add(descriptor.ref);origin=destination;
        }
        if(!motionCurrent(before))return;
        if(events.some(e=>e.kind==='spell_countered'||e.kind==='minion_countered')){
            const fizzle=setFx(effectNode('fx-fizzle',destination,'已反制'),'countered',descriptor.ref);
            await animateElement(fizzle,[{opacity:1,transform:'translate(-50%,-50%) scale(1)'},{opacity:0,transform:'translate(-50%,-50%) scale(.4)'}],{duration:180}).finally(()=>fizzle.remove());
        }else await projectileFeedback(before,origin,descriptor.targets||[]);
    }else if(a?.type!=='attack'){
        if(origin)await Promise.all([animateElement(origin.el,[{filter:'brightness(1)'},{filter:'brightness(1.7)',offset:.4},{filter:'brightness(1)'}],{duration:180}),projectileFeedback(before,origin,descriptor.targets||[])]);
    }
    if(!motionCurrent(before))return;
    let cursor=before.observation.event_cursor;
    for(const event of completedAttacks(before,data)){
        if(!motionCurrent(before))return;
        const window=events.filter(e=>e.sequence>cursor&&e.sequence<=event.sequence);
        const dies=window.some(e=>e.kind==='minion_died'&&(e.target?.ref||e.source?.ref)===event.source.ref);
        await animateAttack(before.cards[event.source.ref]||after.cards[event.source.ref],before.cards[event.target.ref]||after.cards[event.target.ref],{
            before,dies,onImpact:()=>{healthFeedback(before,window);before.fx.deathTasks.push(deathFeedback(before,window));}
        });cursor=event.sequence;
    }
    healthFeedback(before,events);await Promise.all([...before.fx.deathTasks,deathFeedback(before,events)]);
}
async function projectileFeedback(before,from,targets){
    if(!motionCurrent(before)||!from)return;
    await Promise.all([...new Set(targets)].map(async ref=>{
        const to=before.cards[ref]||before.after.cards[ref];if(!to||ref===from.ref)return;
        const projectile=setFx(effectNode('fx-projectile',from),'projectile',ref);
        try{await animateElement(projectile,[{transform:'translate(-50%,-50%) scale(.4)',opacity:0},{opacity:1,offset:.12},{transform:`translate(calc(-50% + ${to.x-from.x}px),calc(-50% + ${to.y-from.y}px)) scale(1.15)`,opacity:1}],{duration:210,easing:'ease-in'});}finally{projectile.remove();}
    }));
}
async function animateOutcome(before,data,a,after){
    if(!motionCurrent(before))return;
    const effects=[],events=recentEvents(before,data),operation=before.fx.action;
    const transfer=(at,face,from,kind,options={})=>{
        const visibility=at.el.style.visibility;at.el.style.visibility='hidden';before.fx.moved.add(at.ref);
        effects.push(flyCard(before,face,from,at,kind,options).finally(()=>{at.el.style.visibility=visibility;}));
    };
    if(operation?.kind==='hand'&&operation.operation!=='trade'){
        const at=after.cards[operation.ref],deck=after.decks[operation.player];
        if(at&&deck)transfer(at,at,deck,operation.operation+'-return',{reveal:!at.back});
        else if(deck&&after.hands[operation.player]){
            const back={...deck,zone:'hand',back:true};effects.push(flyCard(before,back,deck,after.hands[operation.player],operation.operation+'-return'));
        }
    }
    const draws=new Set(events.filter(e=>e.kind==='card_drawn').map(e=>e.target?.ref).filter(Boolean));
    const additions=new Map(events.filter(e=>['card_added_to_hand','card_moved_to_hand','card_returned'].includes(e.kind)).map(e=>[e.target?.ref,e]));
    let drawIndex=0;
    for(const event of events.filter(e=>e.kind==='card_burned')){
        const deck=after.decks[event.player_id],hand=after.hands[event.player_id];if(!deck||!hand)continue;
        const ref=event.target?.ref,cid=event.target?.card_id;
        const face={...deck,zone:'hand',naturalWidth:90,naturalHeight:126,back:!cid,
            face:cid?visualFace(card({ref:'cosmetic',card_id:cid,kind:'unknown',zone:'hand'}).querySelector('.card')):null};
        effects.push((async()=>{
            await flyCard(before,face,deck,{...hand,width:90,height:126},'burn',{reveal:!!cid,ref});
            if(!motionCurrent(before))return;
            const ash=setFx(effectNode('fx-burn',hand,'卡牌被烧毁'),'burn-ash',ref);
            await animateElement(ash,[{transform:'translate(-50%,-50%) scale(.7)',opacity:1},{transform:'translate(-50%,-80%) scale(1.3)',opacity:0}],{duration:190}).finally(()=>ash.remove());
        })());
    }
    for(const [ref,at] of Object.entries(after.cards)){
        const previous=before.cards[ref],c=after.entities[ref],old=before.entities[ref];
        if(at.zone==='hand'&&!before.fx.moved.has(ref)){
            if(draws.has(ref)){
                transfer(at,at,after.decks[at.owner],'draw',{reveal:!at.back,delay:Math.min(drawIndex++*35,105)});
            }else if(previous?.zone==='board'){
                transfer(at,at.back?{...previous,back:false}:at,previous,'return',{flip:at.back});
            }else if(!previous&&additions.has(ref)){
                const event=additions.get(ref),from=before.cards[event.source?.ref]||after.cards[event.source?.ref]||after.hands[at.owner];
                transfer(at,at,{...from,width:at.width*.35,height:at.height*.35},'created-card');
            }
        }
        if(at.zone==='board'&&(!previous||previous.zone!=='board')){
            effects.push(animateElement(at.el,[{transform:'translateY(-10px) scale(.7)',opacity:.3},{transform:'translateY(2px) scale(1.05)',opacity:1,offset:.7},{transform:'scale(1)',opacity:1}],{duration:240}));
            const ring=setFx(effectNode('fx-summon-ring',at),'summon',ref);
            effects.push(animateElement(ring,[{transform:'translate(-50%,-50%) scale(.3)',opacity:.9},{transform:'translate(-50%,-50%) scale(1.35)',opacity:0}],{duration:280}).finally(()=>ring.remove()));
        }else if(previous&&!before.fx.moved.has(ref)){
            const dx=previous.x-at.x,dy=previous.y-at.y;
            if(Math.hypot(dx,dy)>2){
                const el=at.el.closest('.entity-wrap')||at.el,base=getComputedStyle(el).transform;
                effects.push(animateElement(el,[{transform:`translate(${dx}px,${dy}px) ${base==='none'?'':base}`},{transform:base}],{duration:210}));
            }
        }
        if(c&&old&&c.card_id!==old.card_id&&at.zone==='board')effects.push(animateElement(at.el,[{filter:'brightness(2)',transform:'scale(.8) rotateY(70deg)'},{filter:'brightness(1)',transform:'scale(1) rotateY(0deg)'}],{duration:240}));
        else if(c&&old&&(c.attack!==old.attack||c.max_health!==old.max_health))effects.push(animateElement(at.el,[{filter:'brightness(1)'},{filter:'brightness(1.8)',offset:.3},{filter:'brightness(1)'}],{duration:230}));
    }
    if(data.observation.turn!==before.observation.turn){
        const banner=setFx(effectNode('fx-turn-banner',{x:0,y:0},data.observation.active_player===data.seat?'你的回合':'对手回合'),'turn');
        // The banner and numbers are cosmetic; they do not hold the input lock.
        void animateElement(banner,[{opacity:0,transform:'translate(-50%,-50%) scale(.85)'},{opacity:1,transform:'translate(-50%,-50%) scale(1)',offset:.2},{opacity:1,offset:.6},{opacity:0,transform:'translate(-50%,-50%) scale(1.05)'}],{duration:480}).finally(()=>banner.remove());
    }
    await Promise.all(effects);
}
