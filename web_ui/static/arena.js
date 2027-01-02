// Match configuration and public progress only. Decisions stay on the host.
function shortModel(m){
    if(!m)return '手动';
    const [,label,extra]=m.name.split(/\s*·\s*/);
    if(!label)return m.name;
    if(label.includes('模仿学习')&&extra)return '模仿'+extra.replace(/\s/g,'');
    if(label==='训练机存档')return extra||label;
    if(label==='第一代专家')return extra==='试训终版'?'试训终版':'第一代试训';
    if(label==='V2 训练中')return 'V2 '+extra;
    return label.replace(/\s/g,'').replace('联赛第','联赛').replace('万局','万');
}
function initArena(){
    Object.assign(errors,{
        invalid_model:'模型与套牌不匹配，请刷新版本后重选。',invalid_deck:'当前套牌未通过组牌校验。',
        registry_unavailable:'模型清单暂不可用，可刷新版本或使用上方测试场。',match_locked:'模型对局不能修改手牌、资源或座位。',
        policy_unavailable:'推理服务未启动或超时，请重试。',policy_failed:'模型推理失败，请重试或更换版本。',bad_policy_reply:'模型返回的动作与当前局面不匹配。'
    });
    const panels=[...document.querySelectorAll('#lineup article')];
    const roles={mage:'法师',warrior:'战士',druid:'德鲁伊',warlock:'术士',shaman:'萨满',hunter:'猎人',rogue:'潜行者',priest:'牧师',paladin:'圣骑士',death_knight:'死亡骑士',demon_hunter:'恶魔猎手'};
    let registry,mode='play',loading=false;
    function versions(i,previous){
        const deck=$('deck'+i).value, picker=$('model'+i), panel=panels[i];
        const d=registry.decks.find(d=>d.id===deck);
        const manual=!i&&mode==='play';
        panel.querySelector('h2').textContent=(i?'上方 · ':manual?'我方 · ':'下方 · ')+roles[deck];
        panel.querySelector('img').src='/assets/'+d.hero+'.webp';
        picker.hidden=manual;
        const options=registry.models.filter(m=>m.deck===deck);
        picker.title='';
        const groups=new Map();
        for(const m of options){
            const label=m.group||'其他';
            if(!groups.has(label)){
                const group=node('optgroup');group.label=label;groups.set(label,group);
            }
            groups.get(label).append(new Option((m.recommended?'★ ':'')+m.name,m.id));
        }
        picker.replaceChildren(...groups.values());
        picker.value=options.find(m=>m.id===previous)?.id||options.find(m=>m.recommended)?.id||options[0]?.id||'';
        picker.onchange=()=>{
            const m=options.find(m=>m.id===picker.value);
            picker.title=m?.name||'';
            panel.querySelector('p').textContent=manual?'手动操作':m?(m.recommended?'★ 推荐 · ':'')+(m.name.split(' · ').slice(1).join(' · ')||m.name):'该职业暂无已保存模型';
        };
        picker.onchange();
    }
    function choose(next){
        mode=next;
        for(const button of document.querySelectorAll('#modes button'))button.setAttribute('aria-pressed',button.dataset.mode===mode);
        $('start-match').textContent=mode==='watch'?'开始观战':'开始对战';
        if(registry)for(const i of [0,1])versions(i,$('model'+i).value);
    }
    async function load(){
        if(loading)return;
        loading=true;$('model-info').textContent='读取模型…';
        try{
            const data=await api('models');
            if(!data.decks.length||!data.models.length)throw new Error(errors.registry_unavailable);
            registry=data;
            for(const i of [0,1]){
                const picker=$('deck'+i),selected=picker.value;
                picker.replaceChildren(...registry.decks.map(d=>new Option(d.name,d.id)));
                picker.value=registry.decks.some(d=>d.id===selected)?selected:['mage','warrior'][i];
                picker.onchange=()=>versions(i);
            }
            choose(mode);
            $('model-info').textContent=registry.decks.length+' 套牌 · '+registry.models.length+' 个模型版本';
        }catch(e){$('model-info').textContent=e.message;}
        finally{loading=false;}
    }
    for(const b of document.querySelectorAll('#modes button'))b.onclick=()=>choose(b.dataset.mode);
    $('reload-models').onclick=load;
    $('open-match').onclick=()=>{
        stopBotTimer();hidePreview();notice('');$('choice').hidden=true;
        $('opponent-mode').disabled=false;$('opponent-mode').value='ai';
        $('game').hidden=true;$('welcome').hidden=false;$('back').hidden=false;
        $('open-match').hidden=true;$('legacy').hidden=false;$('score').hidden=true;
        if(message.matchup){
            choose(message.matchup.mode);
            if(registry)message.matchup.sides.forEach((s,i)=>{$('deck'+i).value=s.deck;versions(i,s.model?.id)});
        }
        load();
    };
    $('back').onclick=()=>work(async()=>render(await api('view')));
    $('start-match').onclick=()=>{
        if(loading||!registry){notice('请先加载模型清单。');return;}
        const sides=[0,1].map(i=>({deck:$('deck'+i).value,model:!i&&mode==='play'?null:$('model'+i).value}));
        if(!sides[1].model||mode==='watch'&&!sides[0].model){notice(errors.invalid_model);return;}
        work(async()=>{
            const d=await api('create',{preset:'models',mode,sides});
            saveToken(d.token);botPaused=false;pauseAfterWork=false;botClientError='';resetArmed=false;
            render(await api('view'));
        });
    };
    load();
}
function matchBar(data){
    const match=data.matchup,watch=match?.mode==='watch',o=data.observation;
    $('legacy').hidden=!!match;$('score').hidden=!match;$('test-controls').hidden=!!match;
    $('open-match').hidden=!!data.handoff;$('back').hidden=true;$('pace').hidden=!match;
    document.body.classList.toggle('model-game',!!match);
    $('end').hidden=watch;
    if(!match)return;
    const labels=match.sides.map((s,i)=>{
        const el=$('score').querySelectorAll('span')[i];
        el.replaceChildren(node('strong',(i?'上':'下')+' · '+s.name),node('small',shortModel(s.model)));
        el.title=s.model?.name||s.name;
        el.classList.toggle('active',o.status==='playing'&&data.actor===i+1);
        return i?'上方':'下方';
    });
    const who=labels[data.actor-1];
    const stage=o.status!=='playing'?(o.winner?labels[o.winner-1]+'获胜':'平局'):
        o.opening_stage==='mulligan'?who+'换牌':watch?who+'行动':data.actor===1?'你的回合':'模型行动';
    $('status').textContent='第 '+o.turn+' 回合 · '+stage+' · '+data.steps+' 步';
}
function matchHint(){
    const o=message.observation;
    if(message.opponent.error||botClientError)return '模型暂停 · '+(errors[message.opponent.error]||botClientError||'请重试');
    if(o.status!=='playing')return o.winner?(o.winner===1?'下方':'上方')+' · '+(message.matchup.sides[o.winner-1].model?.name||'你')+' 获胜':'对局结束';
    if(message.opponent.mode!=='ai')return '已暂停 · 可继续对局';
    if(message.matchup.mode==='play'&&message.actor===1)return o.pending_choice?'请选择卡牌':'轮到你行动';
    const event=message.events.findLast(e=>['card_committed','attack_finished','hero_power_started','location_used','choice_made','turn_started','minion_summoned','minion_died'].includes(e.kind));
    const model=message.matchup.sides[message.actor-1].model;
    if(!event)return model.name+' · 正在决策';
    const c=event.card_id?name(event):event.source?.card_id?name(event.source):'';
    return (event.player_id===1?'下方':'上方')+' · '+eventNames[event.kind]+(c?' '+c:'');
}
