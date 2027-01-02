# 验证 Rust 内核

日常只选受影响的测试。以下命令均从仓库根目录执行，常规测试不需要 Python 或外部卡库。

```sh
cargo test --release --locked --lib reference_tests
cargo test --release --locked --lib catalog
cargo test --release --locked --lib history_scenarios
cargo test --release --locked --lib spell_scenarios
```

[37.2.2 固定对局](../fixtures/37.2.2/)为 Rust 自身回归样本，包含 4 局 521 步，独立于旧 Python 对照。两份场景增量按名称覆盖旧版的受影响预期，遇到不再合法的旧指令就验证拒绝及回滚，在该处分叉结束，不把旧轨迹尾部计为通过。旧版原件保留在 fixtures 根目录。历史交接轨迹的重放依赖相应版本的费用、候选顺序和动作。

[固定对局](../src/standard/reference_tests.rs)逐步比对两位玩家可见的观察、合法动作、事件、内部核对字段和胜负。牌组注册测试覆盖职业、符文、数量、伙伴和副牌。专项测试读取 [fixtures](../fixtures/) 内的压缩预期数据，来源为拆分前的固定对照。它们不参与发布库构建。更新预期前应先定位差异，保留失败样本。

## 可选的训练接口检查

[训练接口复核](training-interface.md#跨机器复核)给出了 v5、v6、事件、卡面索引与固定轨迹的专项命令。只修改绑定时可复用与本次 Rust 源码一致的 Release 库。

安装 NumPy 后，在仓库根目录执行 `cargo build --release --locked` 和 `python -B -m unittest bindings.test_bridge`。检查数组与旧接口逐步一致、空闲和错误行清零、分支凭证、混合重置与旧样本保留。普通 Rust 构建不依赖 NumPy。

## 网页专项

```sh
cargo test --release --locked --features web --lib --bin web -- browser_ rotate_token_and_isolate_sessions standard::training::checks::training_preset_fingerprints
```

测试覆盖五种开局、合法动作提交、电脑托管、私有选择、回合权限、交接和原训练指纹。实测界面时使用[网页入口](../README.md#网页对战)，核对拖拽、目标高亮、加牌、预备、抉择和暂停托管。未启用 web 时无需 HTTP 服务或网页素材。

## 可选的外部核对

将用于对照的原项目单独克隆到相邻目录，在包含 Rust 项目的终端执行以下 PowerShell 命令。固定参考版本的测试脚本会运行种子 1010，生成报告的目录必须尚不存在。

```powershell
git clone https://github.com/Jianhua-Huang/hearthstone-simulator.git ../hs-reference
git -C ../hs-reference checkout --detach a40647493aa1bba02cb240c74764310ae2ba62ea
$job = Join-Path $PWD ('outputs/reference-' + (Get-Date -Format 'yyyyMMdd-HHmmss'))
python -B -X utf8 ../hs-reference/tools/rl_throughput_bench.py --output $job --seeds 1010 --strict
$env:HS_REFERENCE_REPORT = Join-Path $job 'report.json'
cargo test --release --locked --lib upstream_action_trace -- --ignored
```

这项检查用外部报告中的逐步操作和决策方核对固定轨迹，在 Rust 端重放对应的数字动作，并检查参考端操作摘要和终局摘要。四局完整视图的逐步对照使用固定样本。外部报告不得混入训练观察。

## 固定对局分段计时

用 `cargo test --release --locked --lib standard_step_profile -- --ignored --nocapture` 测量四局预设的 546 个决策点。单独测量局面复制与释放，另测包含复制的动作结算，以及下一步合法动作和 v6 观察编码。前两列与结算耗时不能直接相加。计时不设通过阈值。

## 复现异常

保留版本号、双方原始牌组和副牌、种子、先手、逐步操作与观察版本。失败后检查当前玩家视图、合法动作、随机状态和手牌费用是否恢复，再缩小到单个测试。遇到不支持的候选时保留原始结果。

训练交接使用固定的两副原始牌组。离线重放默认完整池。验证受限池时设置 `HS_HISTORICAL_POOL=playable`，复核旧轨迹时使用 `HS_HISTORICAL_POOL=full`。将 `HS_HANDOFF` 指向包含 `lineup.tsv` 和 `failures.jsonl` 的本地目录，再运行以下命令。

```sh
cargo test --release --locked --lib replay_training_failures -- --ignored --nocapture
```

场景 6 至 9 依次对应牌组 1 对 2、2 对 1、1 内战、2 内战。检查时使用与轨迹匹配的卡库。只读取完整行，按模拟器指纹、场景、先手、种子和动作去重。遇到失败时，在候选副本上重做同一步，报告已捕获的阶段、卡号、来源和效果。拼装来源按片段显示。输出仅限本地诊断，可能包含玩家不可见信息。

`accepted` 表示记录内的动作执行完毕，`rejected` 表示最后一步仍被拒绝。前缀分歧和更早失败单列。命令正常退出只表示完成诊断，是否修复需看各条结果和终局。
