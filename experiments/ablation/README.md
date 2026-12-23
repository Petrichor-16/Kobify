# Kobify 两轮消融实验

[Excel 总览与五张明细表](summary.xlsx) · [总表 CSV](summary.csv) · [核验与复算脚本](summarize.py)

两轮共 **300 次正式计时**。第一轮在原作者的精确 KM 上逐项加入模块，第二轮从完整 Kobify 中逐项去掉模块。每个规模包含四张源图、五个版本，每个组合重复三次。

**只在同一轮、同一规模内比较耗时。** 第一轮只计匹配过程，多组任务并行。第二轮从图像处理入口计时，各次转换串行执行。两个 128×128 的绝对时间不能直接相除得到加速比。各模块之间存在交互作用，百分比不能相加。

## 第一轮 · 单项加入

对照为原作者的精确 KM（Optimal）。表中用时为四张图各自三次中位数之和，单位为秒。降幅为节省秒数除以原始 KM 耗时。

| 版本 | 64×64 用时 | 降幅 | 128×128 用时 | 降幅 |
|:--|--:|--:|--:|--:|
| 原始精确 KM | **93.868** | — | **4,729.376** | — |
| 仅稀疏图 | 31.096 | **66.87%** | 1,295.226 | 72.61% |
| 仅竞价热启动 | 42.345 | 54.89% | 853.580 | **81.95%** |
| 仅最小堆与增广优化 | 85.563 | 8.85% | 4,295.743 | 9.17% |
| 仅空间剪枝 | 92.963 | 0.96% | 4,672.064 | 1.21% |

64×64 时单独加入稀疏图节省时间最多，128×128 时竞价热启动节省最多。空间剪枝在两档的合计降幅都很小，个别图片还出现了耗时增加。

[第一轮实现及计时说明](single-module/) · [64×64 数据](single-module/64x64/) · [128×128 数据](single-module/128x128/) · [最优值核验](single-module/certificates.csv)

## 第二轮 · 逐项去除

对照为完整 Kobify V2。合计方式同上，单位为秒。增幅为增加秒数除以完整 Kobify 耗时。增幅越大，表示保留其他三项时去掉该模块造成的耗时增加越大。

| 版本 | 88×88 用时 | 增幅 | 128×128 用时 | 增幅 | 168×168 用时 | 增幅 |
|:--|--:|--:|--:|--:|--:|--:|
| 完整 Kobify | **0.889** | — | **2.579** | — | **5.797** | — |
| 去掉稀疏图 | 10.646 | **1,097.45%** | 37.094 | **1,338.37%** | 80.727 | 1,292.45% |
| 去掉竞价热启动 | 8.422 | 847.24% | 32.480 | 1,159.43% | 99.162 | **1,610.43%** |
| 去掉最小堆与增广优化 | 1.019 | 14.63% | 3.549 | 37.62% | 9.602 | 65.63% |
| 去掉空间剪枝 | 2.999 | 237.28% | 11.857 | 359.79% | 42.621 | 635.16% |

88×88 和 128×128 下，去掉稀疏图带来的耗时增加最多。168×168 下，去掉竞价热启动后用时达到完整版的 17.10 倍。第二轮三个规模按均值和中位数汇总得到的版本排序一致。

[第二轮实现及计时说明](leave-one-out/) · [88×88 数据](leave-one-out/88x88/) · [128×128 数据](leave-one-out/128x128/) · [168×168 数据](leave-one-out/168x168/)

## 输入与统计

- 目标为 [manba.jpg](../../materials/evidence/manba.jpg)。源图依次为 [wisetree](../../presets/wisetree/source.png)、[blackhole](../../presets/blackhole/source.png)、[cat](../../presets/cat/source.png)、[colorful](../../presets/colorful/source.png)。两轮用的是同一批文件。
- 距离滑块固定为 13，距离系数为 1664 除以边长后向下取整。目标长边预处理为 512，使用居中裁切和 Lanczos3 缩放。每个像素的匹配代价为 255 × (ΔR² + ΔG² + ΔB²) + p² × (Δx² + Δy²)²。
- 每组仅有三次测量，取中位数降低单次系统波动的影响。保留全量计时与均值，未剔除样本。各图、各规模的五个版本都得到相同的匹配总代价。小幅变化不代表统计显著。
- 每个规模内，`trials.csv` 合并 60 条逐次原始记录，`summary.csv` 列出 20 组统计，`paired.csv` 列出 48 条同图同轮的配对比较。实验总表的 `median_total_s` 是四个中位数之和，`mean_total_s` 是四个均值之和，`all_12_runs_s` 是同一版本的 12 次累计实测秒数，均按未舍入值计算。
- 总表的 `effect` 为 saved 时表示节省，为 added 时表示增加。`effect_pct` 以百分点数值记录，例如 66.87 表示 66.87%。`time_over_control` 为当前用时除以对照用时。分图统计表沿用各轮原有格式，配对表的比例使用小数。

## 复核数据

在仓库根目录执行以下命令。只需 Python 3 标准库。脚本会校验 300 条计时的完整性、排列检查、匹配代价、配对结果和分图统计，随后重建实验总表 CSV。

```bash
python experiments/ablation/summarize.py
```

## 复现实验

基于 [Kobify 7338257](https://github.com/Petrichor-16/Kobify/tree/7338257b23ec54b1aa3356292b3d69d0e4f6e9f6) 的求解器和 [Spu7Nix 原始 KM](https://github.com/Spu7Nix/obamify/blob/ade93e2f7e02942f7eac0e5dbf0b17b4f2544904/src/app/calculate/mod.rs)。正式计时使用 Windows、Intel Core i7-13700HX 和 Rust 1.85.1 GNU 优化构建。发布版构建脚本将实验代码复制到 `target/ablation`，用仓库的 Cargo.lock 编译，避免依赖实验机的绝对路径。新构建、系统负载和处理器分配都会影响复测时间。

```powershell
python experiments/ablation/build.py
```

构建完成后自动在 32×32 上运行四张图、十种配置的匹配代价检查。使用 `--smoke-only` 可单独重复这项检查。完整计时任务耗时较长，原调度脚本面向 Windows，第一轮的 CPU 亲和性配置要求逻辑处理器编号 0 至 22 可用。

```powershell
python target/ablation/single-module/code/run.py
python target/ablation/leave-one-out/code/run.py
python experiments/ablation/summarize.py --rerun
```

复测写入 `target/ablation`，已完成的逐次记录会跳过。两轮都跑完后，复测总表在 `target/ablation/summary.csv`。已发布的 CSV 和 Excel 保持不变。
