# 标准对局训练接口 v5 / v6

在仓库根目录运行 `cargo build --release --locked --lib`。Python 端安装 NumPy，确保 `CARGO_TARGET_DIR` 与编译时一致。默认 `Batch()` 保留 v5，`version=6` 和 `history=True` 可独立开启，均用于标准场景 4、5 或注册牌组。Python 只负责适配，牌表和战斗规则由 Rust 执行。

```python
from bindings.bridge import Batch, reset
from bindings.policy import card_index, decode_row

cards = card_index()  # 进程内复用，训练侧自行建立稠密词表
with Batch(2, version=6, history=True) as batch:
    point = batch.run_arrays([reset(1010), reset(1101, scene=5)])
    cursors = [[[1, 0, 0], [2, 0, 0]] for _ in range(2)]
    indices = []
    for i, row in enumerate(point.policy):
        assert point.status[i] == 1
        state, moves = decode_row(row, cards)
        # 仅演示起手保留全部，实际训练按全表打分
        indices.append(next(m["index"] for m in moves
                            if m["kind"] == "choose" and not m["selected"]))
    point = batch.run_arrays(point.step(indices))
```

## 每路决策

`status` 为 1 才解析。0 为空闲，负值依次表示设置错误、过期凭证、非法动作、预算耗尽、未支持效果、容量不足。失败后原决策仍可查询，命令为 `[5,0,0,0]`。空闲与失败行清零。重置为 `[1,scene,seed,first]`，步进只用 `point.step(indices)`，空闲或终局传 -1。数组入口拒绝指定观察方、全知审计及旧事件命令 3、4、6。凭证、游标和全知状态不得进入模型。

每行 int64 为 `n,m,obs[n],actions[m,4],零填充`。按当前 actor 归属样本，连续行动与对手回合中的选择都可能发生。winner 非零时 m=0，终局行采用座位 1 视角，不要把这行作为座位 2 的输入。训练时屏蔽投降，保留结束回合，唯一合法动作仍要执行。参考实现见 [policy.py](../bindings/policy.py)，其逐行字典适合核对，正式批量训练可按相同字段向量化。

### 观察顺序

下表用 *N 表示重复 N 次。座位恒为 1、2，不随视角翻转。卡号 0 表示无、未知或匿名选项，未知身份需结合所在字段判定。布尔量用 0、1。

| 顺序 | 长度与取值 |
|---|---|
| 公共头 | 7 项 version、turn、active、actor、winner、pending、N。active 为回合方，actor 为行动方，终局为 0。pending 为待选座位，无选择为 0 |
| 选项 | [卡号、可见槽位] *N。仅选择者获得选项，来自牌库的不可追踪对象槽位为 0 |
| 双方区 | 依次座位 1、2。每方先读 18 项英雄卡号、生命、护甲、攻击、已攻击次数、技能卡号、技能使用计数、当前法力、法力上限、临时法力、待过载、锁定、兆示、灌注、武器卡号、耐久、牌库张数、手牌张数 H |
| 每方区内的手牌和场面 | [卡号、报价、预备回合、临时、进度] *H。对手手牌只保留已知牌号，费用 -1，其他字段 0。再读场面数 B 和 [卡号、攻击、生命、最大生命、标志、沉默、本回合入场、已攻击次数、耐久、休眠或冷却、冻结、使用计数] *B |
| 双方区之后 | 尸体数 *2。若接下来还有基础段且首值非负，依次读双方的奥秘数 S 和 [卡号、职业码] *S，依挂入顺序，敌方卡号为 0 |
| 可选段 | 按下表解析，直至 v5 扩展起点。未出现则该段为空或取默认值 |
| v5 扩展 | 自己的技能报价、已生效灌注、H、[攻击、生命、最大生命、标志、耐久] *H、赠礼数 G、赠礼编号 *G。之后按 [槽位、数量、赠礼编号列表] 读完，末尾一个长度值 L5 |
| v6 追加 | viewer、mana、schools、damaged、hit_mask、attack_mask、location_mask、choice、required、L6=9 |

长度值均不含自身。v6 先从尾部移除 L6+1 项，再按末项 L5 定位 v5。保留原版号的 v5 与 v6 的其余公共内容一致。场面冷却 -1 为无限休眠，-2 为裂隙，-3 为特殊进度对象，进度见最后一项。普通正值按卡面解释为冷却或休眠。普通标志从最低位依次为嘲讽、突袭、风怒、圣盾、复生、冲锋、吸血、剧毒、潜行、古神、扰魔。

| 标签 | 后续字段 |
|---|---|
| -1 | 回合方、毫秒、是否由另一方决策 |
| -2 | 双方永恒生命计数 |
| -3 | 每方主技能已用次数、有无额外技能。存在时追加技能卡号、已用次数、费用 |
| -4 | 数量及 [场位、储备剩余] |
| -5 | [费用、攻击、生命、显示名编码、种族编码] *N，以实际显示值为准 |
| -6 | 双方法力上限，默认 10 |
| -7、-8 | 每方分别读数量。-7 每项为光环卡号、剩余时间，-8 每项为任务卡号、1、进度、目标、是否完成 |
| -9、-10、-11 | 各段先读数量，分别为 [手牌槽、攻击加成、生命加成]、[槽位、刻录法术]、[槽位、附加战吼] |
| -12 | 数量及 [场位、发射费用或 -1、部件数、部件卡号列表] |

v6 的 mana 直接取观察者当前法力。schools 从低到高为奥术、邪能、火焰、冰霜、神圣、自然、暗影。damaged 为自己回合内不同受伤友方角色数，4 表示 4+，计入后阵亡仍占用名额。hit_mask 只标记前四名中仍在场且未重新入场者。非自己回合 schools、damaged、hit_mask 为 0。三个 mask 均以位 0 表示英雄，位 1 至 7 表示从左到右的己方场位。可攻击和可激活以当下合法表是否含该来源的 4、7 类动作为准，v5 可直接据此推导。choice 为 0 无、1 起手、2 单选、3 定数多选，required 分别为 0、-1、1、所需项数。

### 四元动作 [op,s,t,arg]

绝对槽位 0 表示无目标，1、2 为英雄，5、6 为武器附着槽，10 至 16 和 20 至 26 为双方场位，30 至 39 和 40 至 49 为双方前十张手牌。第 11、12 张的目标槽位为 50、51（第一方）和 52、53（第二方）。v5 与 v6 均沿用可变长度手牌段，训练器读取实际张数，不能固定截断到 10 张。打牌和手牌操作的 s 单独从 1 起算。不要按来源或目标去重。解码器保留 index，并给出插入前左右邻居的槽位和牌号，边界为 0。

| op | s、t、arg |
|---|---|
| 0、1 | 投降、结束回合，后三项为 0 |
| 2 | 手牌序号、目标、参数。无站位通常为 -1，普通随从或地标位置从 0 开始。placement=either 时对侧站位加 8。two_targets 时参数是第二目标 |
| 3 | 0 主技能或 1 额外技能、目标、分支卡号或 0 |
| 4 | 攻击者槽、目标、0 |
| 5 | 0、0、选项位掩码。位 k 对应第 k 个选项，起手 0 为全留，多选遵循合法行 |
| 6 | 手牌序号、0、操作号，0 预备、1 交易、2 锻造 |
| 7 | 地标场位、目标或 0、0 |
| 8 | 技能来源场位、目标、技能卡号 |
| 9 | 裂隙场位、目标手牌槽、0 |
| 10 | 星舰场位、0、0 |

打牌 arg≤-10 时计算 `k=(-10-arg)%8`，`arg+k` 为分支码，按来源索引的 branches 匹配。只有站位牌才把 k 作为位置。没有静态匹配的分支保留原码，不能推断成首选。选项按上下文与序号区分，即使匿名或具有相同卡号也不可合并。

## 卡面索引

`bindings.bridge.card_index_tsv()` 返回 UTF-8 TSV 字节，`bindings.policy.card_index()` 按运行时编号缓存。code 通常取 FNV-1a 32 位低 31 位，保留 0。请通过导出索引查编号。`YOP_030` 与 `TIME_059`、`TLC_479` 的拼装结果冲突，后者保留原编号 `445028039`，前者使用 `YOP_030#1` 的编号 `2078569447`，卡号仍为 `YOP_030`。导出按固定顺序检查冲突。origin 区分 collectible、token、dynamic、label。group 表示卡库分组，不能单独用来判断当前构筑是否合法。固定补丁的不可收集卡面及本地衍生形态见 [名单](../catalog/training_tokens.txt)。纯历史随机池的缺失卡面不导出。匿名选项以本次决策的选项位置标识。职业码可按 label 查找。

索引包含费用、攻防、耐久、种族、法术派系、标志和关键词、法伤、战吼、亡语、稀有标志、目标、条件、触发、站位与分支。动态卡以合成后的基础数值和 flags 为准。status 为注册、缺失、仅场上或未解析，注册不代表已穷尽所有生成路径。[首批效果](../catalog/training_effects.tsv) 每段为窗口/条件/效果/目标/基础值，以 | 分隔。部分脚本仅提供概要，unknown 不得当作没有效果。费用变化、合法性和实际结算由模拟器决定。

### 帝国余孽

[两套原始牌表](../fixtures/training_decks.json) 保留原始 30 张牌。基准卡库为 37.0.0.255026，另将国服 [37.2 亚煞极之战](https://hs.blizzard.cn/news/24316976/)的[帝国余孽](https://hstopdecks.com/cards/BE_EVENT_107)作为构筑扩展接入。混合战的两张 BE_EVENT_107 可原样注册。未将其加入旧版随机池，也未整体升级环境。

帝国余孽为战士 3 费 3/3 史诗随从。护甲足够时战吼扣 3 点，按现有选择动作提交，不要求携带克苏恩。技能按 [37.0.2 国服平衡公告](https://hs.blizzard.cn/news/24307311/)和[技能清单](https://hscollections.app/zh-cn/old-gods/cthun)核对。掩码 1 为对敌方随机分配 6 点伤害，2 为随机强化两个其他友方随从 +2/+2，4 为对敌方随从造成 5 点伤害并吸血，8 为召唤两个 2/2 嘲讽。选 4 时有合法目标会再给出目标菜单，使用选项的槽位区分同名随从。无目标时沿用原引擎允许选择、无伤害的处理，待国服校准。旧版克苏恩和其他触发者仍按固定基准结算。同一衍生牌 BE_013t5 在旧索引中为 2/3，请按当前观察读取实际身材。

## 单回合导入 v1

使用新版动态库和同一份绑定。普通整局仍可使用 v5/v6。导入要求训练模式、v6 和事件流同时开启。

```python
from pathlib import Path
from bindings.turn import snapshot_from_archive
from bindings.bridge import Batch

game = Path(r"D:\ChatGPT\skydive\training-archive\codex100\0069717ce36a5ed1")
snapshot, diag = snapshot_from_archive(game, frame=24)
with Batch(1, training=True, version=6, history=True) as batch:
    root = batch.load_turn(0, snapshot, seed=42, mode="strict")
    page = batch.read_events([[2, 0, 0]], capacity=128)
    while page.more[0]:
        page = batch.read_events(page.cursor, capacity=128)
    with batch.fork(0) as branch:
        point = branch.one((5, 0, 0, 0))
        move = (3, 0, diag["slots"][69], 0)  # 火焰冲击指定第二只突牙
        point = branch.one(point.step(point.policy[1].index(move)))
        final = branch.one(point.step(point.policy[1].index((1, 0, 0, 0))))
        print(branch.turn_status(), final.policy[0][:7])
    assert batch.one((5, 0, 0, 0)) == root
```

- [归档适配器](../bindings/turn.py)按 frame 逐行合并可见前缀。批处理用 `snapshots(game_dir)` 单次扫描，返回 `(frame, (snapshot, diag))`。可复用快照，勿修改内部字典。仅在 ready 的局号、帧号、回合、法力和双方场上及己方手牌实体顺序吻合时，取截至该时间的同回合最后一批 GameState 选项之前的公开数值标签。缺少可靠边界则报告 `missing_power_boundary`。不从后续日志恢复身份。
- `diag` 包含原始版本、客户端实体到当前槽位及公开句柄的映射、选项时间、历史摘要与统计缺口、未投射事件、未知卡、假设和卡面差异。槽位只适用于根决策，后续按新动作表操作。内部实体 ID 不作为模型输入。身份不明的抽取、获得牌和秘密不带牌号。上一回合的地标激活在归档中也叫 play，按出发区域区分 打出 3 与激活 19。洗回、变形等没有对应事件类型的记录仅用于恢复。摘要不展开为事件。
- [Rust 导入](../src/standard/turn.rs)接收可信适配器的版本化 JSON。按当前座位、费用、入场、攻击、武器、地标、手牌及公开记忆重建后，由原引擎生成合法动作。成功才替换指定 lane 和 epoch。失败后沿用旧凭证与游标。分叉须重新获取凭证和游标。仅可读我方观察及事件，拒绝全知查询。结束回合结算到换边前，由 `turn_status(lane)` 区分 `ordinary`、`running`、`turn_end`、`terminal`。正常结束没有胜负，动作表为空。新发现等选择用原动作 5 继续。
- `strict` 拒绝缺失关键历史、未知附魔、费用解释不一致等，未知抽取、检索或手牌干涉截断当前动作。它是保守的局部恢复，不能保证每种跨回合触发都已重建。`approximate` 允许记录过的缺失状态和按观察差额调整费用，仍不猜牌序。`sample` 另在本局剩余范围、移出与新增数量一致时按 seed 采样我方牌序，支持霍格复制的传说牌。两种宽松模式都依赖假设。对方手牌、牌库只保留可见信息，均不采样。三种模式都拒绝未决选择、未收录场面、未知对方奥秘和无法恢复的武器法术。
- 导入前可收到 `pending_choice`、`hidden_secret`、`missing_card`、`ambiguous_deck`、`history_partial` 或具体附魔名。原生错误沿用 1–6，新增 7 未知牌库、8 隐藏信息、9 对方决策、10 无法解释的费用、11 快照无效。单 lane 的 `one` 和 `load_turn` 抛出 ValueError，批处理按行返回错误。不要把截断转换成平局或从根动作中删除。
- 完整构筑与实战卡表并非同一补丁。依据可见牌面恢复部分旧卡数值。单回合模式保留实战中观察到的起源熔炉与船长召唤位置、幸运币临时法力、星界坠雨空场限制及奥术涌流两半独立附魔。整局模式维持既有轨迹。历史中未见的秘密状态、完整任务和延迟触发链、未记录的光环来源与跨回合计数仍需专项确认。

离线验收使用相邻的 kept.jsonl 和 bc149.npz 交叉核对旧编码，实战动作仅作标签。以下命令中的输出目录须为新目录。

```powershell
$env:HS_ARCHIVE = 'D:\ChatGPT\skydive\training-archive'
python -B -X utf8 -m unittest bindings.test_turn bindings.test_bridge bindings.test_training
python -B -X utf8 -m bindings.audit_turn $env:HS_ARCHIVE 'D:\ChatGPT\skydive\output\hs-10m\bc149\kept.jsonl' outputs/turn-audit --modes strict sample approximate
```

[审计](../bindings/audit_turn.py)输出 summary.json 和 frames.jsonl。每帧包含模式、种子、归档键、缺口、动作差集和下一帧可见字段差异。分别执行示范首步、另一合法首步和直接结束，首步后优先结束，有选择则取首个可用选项，最多 32 步。同种子重复导入及示范路径，比较根状态、结算、事件与父分支不变性。执行成功不等同于全部路径正确。joint 要求两条路径均能结束、直接结束成功、动作集合一致且已比对的字段无差异。verified_next 再要求有可比的相邻决策且所查字段相同。clean 还要求严格模式且无已知历史缺口。

## 分座位事件 v1

`Batch(history=True)` 开启后，每路、每座位独立维护 `[seat,epoch,offset]`。首次传 [seat,0,0]，座位 0 跳过。下面示例接在取得任一非终局 point 后，训练器持有每路两套 cursors。

```python
requests = [cursors[i][int(row[5])-1] if point.status[i] == 1 and row[5]
            else [0, 0, 0] for i, row in enumerate(point.policy)]
while True:
    page = batch.read_events(requests, capacity=64)
    for i, status in enumerate(page.status):
        if status < 0:
            raise ValueError((i, status))
        if status:
            seat = int(page.cursor[i, 0])
            visible = page.events[i, :page.counts[i]]  # 仅送给本路该座位
            cursors[i][seat-1] = page.cursor[i].tolist()
    if not page.more.any():
        break
    requests = [page.cursor[i].tolist() if more else [0, 0, 0]
                for i, more in enumerate(page.more)]
```

终局可分别读取两侧剩余事件。容量 1 至 4096，超出单页时 more 为真。成功 1、空闲 0、无有效局或座位 -1、跨座位或过期游标 -2。读操作无副作用，失败动作、空闲、重新查询不发布事件。重置后清空两套游标，分叉后从头读子局并按需跳过已有前缀。历史只在宿主侧按局追加，分叉会复制既有前缀。仅受信宿主可选择座位，模型只接收本方数据和可见行，不接触 Batch 对象。

单条为 8 个 int64，按顺序是可见流内序号、回合、关联座位、种类、来源句柄、目标句柄、可见卡号、数值。座位为打出者、动作方或受影响的区域拥有者，奥秘窗口为奥秘拥有者，边界为回合方。句柄 1、2 为英雄，其余按公开进入顺序分配，未知为 0。只跟踪可辨认的场上对象、奥秘和未结束的公开效果来源，进手、洗回或重新进场后不沿用旧身份。来源缺失时保留 0。事件供训练提取历史特征，完整局面仍以观察为准。

| 种类 | 含义与数值 |
|---|---|
| 1、2 | 回合开始、结束 |
| 3、4 | 打出、宣告攻击，秘密牌号对他方遮蔽 |
| 5、6、7 | 抽取、其他获得、回手。数值为当时有无手牌空间。未知牌号为 0，已公开回手保留牌号 |
| 8、9 | 召唤、死亡。数值为从 0 开始的场位 |
| 10、11 | 伤害、有效治疗。数值为结算量 |
| 12、13 | 挂奥秘、公共检查机会。数值为职业编码、窗口号 |
| 14、15 | 奥秘揭示、移除，未揭示移除不暴露牌号 |
| 16、17 | 选择者可见的候选与选择，数值为选项位置、所选掩码 |
| 18、19、20 | 英雄技能、地标、场上技能。英雄技能数值为分支码 |
| 21 | 成功发布决策的边界，数值为 winner。重置也有边界 |

奥秘机会由内核公共检查入口在匹配具体牌前发出。1 至 14 依次为攻击、打牌、死亡、友方死亡、英雄受伤、敌方命中、开始施法、手动技能、耗尽、英雄被攻击、法术完成、从手牌召唤、回合开始、回合结束。直接消费奥秘的路径可结合公开动作和揭示记录判断。事件不输出奥秘候选或排除结论，也不保证覆盖所有特殊脚本。训练端维护最近 64 条与长期统计。当前未提供隐藏标签或独立搜索随机流。

## 历史随从池

`Batch()` 和 `Batch(version=6, history=True)` 默认使用 `historical_pool="playable"`。`training=False` 默认使用 `"full"`。每批可显式设置，分叉和重置保留设置。请配套更新 Rust 库和绑定，已启动进程不会切换模拟器。

| 效果 | 完整池 | 受限池（第 551 批） |
| --- | ---: | ---: |
| 琥珀守卫及含其效果的拼装牌 | 3,315 | 3,315 |
| 恋旧风潮 | 696 | 696 |

上表两个历史入口在两种模式下的名单及顺序均已一致。受限池仅保留存在随从卡面且可从手牌打出的候选，排除仅能在场的牌。每个池保持原顺序与相对权重，候选在抽取前确定。未覆盖的后续效果仍可能返回 `unsupported_effect`。此模式用于采样，不能据此推断正式服概率。

Rust 和原生 C 接口默认完整池。C 调用方可在首次重置前调用 `duel_historical_pool(batch, true)` 开启受限池，成功返回 0。任一路已开局时拒绝更换并返回 -1。训练记录请保存模式和模拟器版本。旧版完整池轨迹使用 `Batch(historical_pool="full")` 重放，重放早期受限池记录还需匹配当时的模拟器版本。旧版本的候选较少，相同种子可能得到不同的随从和合法动作。

## 跨机器复核

同一份源码和锁文件在各机分别执行下列命令。四条轨迹用小端 i64 对观察、完整动作表和双方各自的可见事件计算 FNV-1a 64 位校验值，对照 [固定结果](../fixtures/training_digests.json)。不比较凭证、游标和数组填充。

```sh
cargo test --release --locked --lib -- training::checks preset_reference_matches_views_moves_and_results short_output_does_not_commit
cargo build --release --locked --lib
python -B -m unittest bindings.test_bridge bindings.test_training
python -B -m bindings.bench_policy
```

基准固定重放场景 4、5 的四局，每组预热一次、取三次中位数。包含批量构造命令、重置、步进和可选的行动方分页读取，不计神经网络、终局补读、参考字典解码或静态索引初始化。事件字节数只统计有效记录。
