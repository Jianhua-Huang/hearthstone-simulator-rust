# 炉石对战模拟器 · Rust

一个本地运行的传统对战模拟器，用于验证卡牌互动、复现对局和批量采样。卡库、生成池、拼装和战斗规则都由 Rust 管理。基础对战编译后无需 Python、炉石客户端、外置卡库或网络。可选的模型对战需要本地推理环境。

## 网页对战

Windows 可双击 [start-web.cmd](start-web.cmd)。也可以在仓库根目录执行以下命令，首次使用需要安装 Rust 和下载构建依赖。

```sh
cargo run --release --locked --features web --bin web -- 8765
```

打开 [本地测试场](http://127.0.0.1:8765/)，选择模式后点击「创建 / 重置对局」。默认只监听本机，按 Ctrl+C 退出。更换端口时将命令末尾的 8765 和浏览器地址一起更改。

**手机访问**时，在电脑上双击 [start-lan.cmd](start-lan.cmd)，手机连同一局域网，在浏览器打开窗口打印的地址。轻点或拖动出牌，长按看大图，松手收起。各浏览器独立开局。

局域网模式使用 HTTP 80 端口，仅接受与监听地址前三段相同的 IPv4 来源。请只在可信网络开启，确保该端口空闲且防火墙允许局域网访问。多网卡时可用 `start-web.cmd 192.168.1.10` 指定电脑的实际内网地址。

- 「人机对战」由你操作下方套牌，上方使用所选模型。「双模型对战」可独立选择两边的套牌和版本，包括同职业不同版本。观战从下方视角展示，支持调速、暂停和继续。「刷新版本」重新读取本机清单。
- 模型对战由 Rust 随机决定先手，历史随从使用已实现池，禁止临时改费、加牌和交接。模型异常会暂停在原局面。自动决策由网页逐步请求，关闭页面后停止推进。重启服务会清除对局。
- 顶部的测试场和原预设对战独立保留。测试场从 10 费开始，可搜索中文名、效果或卡牌 ID 加牌。标准对战可选萨满对牧师、法师对战士，支持交换对阵方向和起手换牌。
- 点击或拖动卡牌，按高亮选择目标和随从站位。预备、交易和锻造可拖向己方牌库。默认电脑托管对手，优先随机使用合法操作，不能行动时结束回合。暂停后可手动交接座位。
- 测试场和原预设仅用 Rust 和浏览器。网页服务由 `web` 功能单独启用，训练构建保持默认配置。旧逐卡巡检工作台和自动对战报表未迁入。
- 随仓库提供测试场和预设牌组已有的基础图片。其他图片可将原项目 `web_ui/static/assets/` 下的 WebP 文件放入同名目录后重启，缺图时仍可看名称和效果。

### 可选模型环境

启动服务前可用 `HS_POLICY_ROOT` 指定本地推理项目目录，`HS_POLICY_PYTHON` 指定装有推理依赖的 Python 解释器。推理项目提供 `hs_train/decks/vs365.json`、`output/hs-web-models/manifest.json`、配套权重和 `hs_train/web_policy.py`。权重不随模拟器分发。只有在模型需要行动时才启动推理进程。没有推理环境时仍可进入顶部测试场。

[旧 Python 对照项目](https://github.com/Jianhua-Huang/hearthstone-simulator)独立保留，需要时按[对照步骤](docs/testing.md)下载。

## 跑一局

安装近期稳定版 Rust，进入仓库根目录执行下列命令。

```sh
cargo run --release --locked --example duel
```

[示例](examples/duel.rs)让两个预设牌组按固定策略对战，打印种子、步数和结果。`result=1` 或 `2` 表示获胜方，`3` 表示平局。第一次构建由 Cargo 下载依赖并生成拼装配方，之后可直接运行编译好的程序。

## 从 Rust 调用

```rust
use duel_probe::Duel;

let mut game = Duel::new(4, 1010, 1).unwrap();
game.apply_with(|moves| moves.iter().position(|a| *a == [5, 0, 0, 0])).unwrap();
let observation = game.training_view(game.actor());
```

- 场景 4 是牧师对萨满，5 是萨满对牧师。种子后面的先手编号为 1 或 2。Rust 的 `actor()` 返回从 0 开始的座位索引，直接传给 `legal` 和 `view`。
- `apply_with` 只生成一次当前决策的动作表。回调返回选中的下标，返回 `None` 或越界会拒绝这一步。已有完整动作时可直接调用 `apply`。
- 自选牌组可用 `Lineup::parse` 读取两行以制表符分隔的牌表，再调用 `start(seed, first)`。每行依次填写英雄 ID、碧阿崔克丝的选牌 ID、逗号分隔的三张走私野兽、可选的死亡骑士符文列 `runes=1,0,2`，以及逐张填写的主牌组。两列副牌为空时保留制表符。牌组包含所有随传奇卡加入的伙伴。参见[牌表样本](fixtures/lineups.tsv)。
- [卡库与拼装](catalog/README.md)介绍数据如何维护。[测试说明](docs/testing.md)列出固定对局、专项测试和对照步骤。

## 历史随从池

本地卡库的 3,315 张历史随从均已接入，包含恋旧风潮的 696 张。Python 训练默认使用 `playable`，目前与 `full` 的名单和顺序一致。重放旧记录时请匹配当时的模拟器版本与池模式。Rust 的 `Duel::new` 和 `Lineup::start` 仍使用完整池，训练时可改用 `Duel::new_with_pool` 或 `Lineup::start_with_pool`，最后一个参数传 `HistoricalPool::Playable`。详见[训练接口](docs/training-interface.md#历史随从池)。

## 用 Python 采样

只需 Python 标准库和本仓库的[训练接口](bindings/bridge.py)。先运行 `cargo build --release --locked`，在仓库根目录执行以下示例。

```python
from bindings.bridge import Batch, reset, training_features

with Batch(n=2, threads=2) as batch:
    points = batch.run([reset(1010), reset(1101, scene=5)])
    obs, actions = points[0].policy
    print(training_features(obs))
    points = batch.run([p.step(p.policy[1].index((5, 0, 0, 0))) for p in points])
```

`Batch` 默认使用 v5 玩家观察。只把 `point.policy` 提供给策略。自选牌组用 `Deck` 和 `batch.register(left, right)`，由 Rust 校验。死亡骑士符文按鲜血、冰霜、邪恶排列。分支用 `batch.fork(lane)`，各分支独立取得决策凭证。迁移前需要的 `install_standard` 和 `static.tsv` 已取消。

### 批量训练

[训练接口说明](docs/training-interface.md)提供 v5 / v6 字段表、动作解码、卡面索引和按座位读取历史的示例。默认保留 v5。使用 `Batch(version=6)` 可读取当回合法术派系、受伤计数和可用动作标记，需要历史时再加 `history=True`。

安装 NumPy 后可以直接收发整数数组。Rust 负责结算、观察和合法动作，Python 从每行的合法动作中选一个下标。下例让两局各执行第一个非投降动作。

```python
import numpy as np
from bindings.bridge import Batch, reset

with Batch(n=2, threads=2) as batch:
    point = batch.run_arrays([reset(1010), reset(1101, scene=5)])
    assert (point.status == 1).all()
    indices = np.where(point.policy[:, 1] > 1, 1, -1)
    point = batch.run_arrays(point.step(indices))
```

只将 `point.policy` 交给策略。这是独立的 int64 数组，每行依次为观察长度 n、动作数 m、n 个观察值、m 组四元动作，末尾补零。第 i 路动作表可用 `row = point.policy[i]`、`n, m = row[:2]` 和 `row[2+n:2+n+4*m].reshape(m, 4)` 读取。前一次返回的数组可留作训练样本。

`point.status` 为 1 表示成功，0 表示空闲，负数对应 `ERRORS[-status]`。空闲和出错行的策略数据全零。终局的动作数为零。用下标 -1 跳过该路，或在提交前把 `commands = point.step(indices)` 中的 `commands[i]` 换为 `reset(seed)`。调用 `batch.run_arrays(commands)` 即可继续。用 `(5, 0, 0, 0)` 重新读取当前决策，例如分叉后取得新凭证。

## 支持范围

国服传统标准对战基线为 [37.2.2.260747](https://hs.blizzard.cn/news/24323167/index.html)，含 1,328 张构筑候选。历史随从已逐张验证一条出牌路径，部分交互和特殊规则仍待国服校准，详见[项目状态](docs/project-status.md)和[限制清单](docs/mechanism-backlog.md)。遇到 `unsupported_effect` 时该步回滚，记录提交号、牌表、种子、先手和操作序列。中断不计作输赢。

项目代码采用 [AGPL-3.0-only](LICENSE)。游戏名称与来源数据的权利归相应权利人，见[第三方声明](THIRD_PARTY_NOTICES.md)。
