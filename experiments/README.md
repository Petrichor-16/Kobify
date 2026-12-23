# 如何复现实验

在仓库根目录运行以下命令。前三项分别执行正确性检查、四模式对照和自定义目标大图测试。最后一项只需 Python 3 标准库，用于检查历史 CSV 中的总代价和计算 V1 中位数。

```powershell
cargo run --locked --release --bin measure -- --check
cargo run --locked --release --bin measure -- "cat,64,13,3,four"
cargo run --locked --release --bin measure -- "cat+cat2,160,13,3"
python experiments/recount.py
```

| 文件 | 如何解读 |
| --- | --- |
| [history](history/) | 早期窗口与堆的试验、汇总及反例日志 |
| [v1.csv](v1.csv) 与 [v1_summary.csv](v1_summary.csv) | V1 原始值与中位数。306.7 倍来自 cat、默认目标、64×64、P=13、三次中位数 |
| [current.csv](current.csv) | V2 的 9 条单次记录，时间单位为毫秒。相同条件下原版 17715.631 ms，完整优化版 59.055 ms |
| [current_check.txt](current_check.txt) | 回归检查输出 |
| [custom_reported.csv](custom_reported.csv) | 私人图片的匿名单次观察，单位为秒。部分计时与后台任务重叠，仅用于排障 |

计时排除读图、缩放、预览与额外复核。只比较相同输入和参数下的 score。original 为原始 KM，no_bid 关闭竞价并保留并行检查，serial 开启竞价并使用单线程，optimized 启用完整优化。检查程序和求解器共用代价函数。详见 [实验说明](../docs/algorithm.md)。

## 两轮消融实验

[单项加入与逐项去除的总表、分图数据和复现代码](ablation/) 收录 300 次正式计时。第一轮以原始精确 KM 为对照，第二轮以完整 Kobify 为对照。两轮的计时范围与并发方式不同，请在同轮同规模内比较。
