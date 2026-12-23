# 第一轮 · 单项加入

[返回总览](../) · [64×64](64x64/) · [128×128](128x128/) · [参考最优值](certificates.csv)

本轮保留两个完整规模，共 120 次计时。对照为 Spu7Nix 的原始精确 KM，取自 [process_optimal](https://github.com/Spu7Nix/obamify/blob/ade93e2f7e02942f7eac0e5dbf0b17b4f2544904/src/app/calculate/mod.rs)，仅去掉界面回调与计时外计分。未完成的 192×192 和 Fast 试跑均未纳入。

| 版本 | 实现 |
|:--|:--|
| original | 完整图，线性扫描最小松弛量，显式更新顶标 |
| sparse | 5×5 邻域起步，每行每轮最多补 8 条边，超过 256 条转全行。只存列号，全图检查无空间剪枝 |
| auction | 在完整图上分阶段竞价，每次出价遍历所有列。重建可行顶标后由原始 KM 补全匹配 |
| heap | 完整图上用二叉最小堆选点，延迟更新顶标。每次增广清空访问标记 |
| prune | 在行顶标初始化和松弛更新时，用空间下界排除不可能改善当前值的颜色计算 |

[计时入口](code/bench.rs) · [KM 各版本](code/kernels.rs) · [调度脚本](code/run.py) · [源码许可](code/LICENSE)

仅计算匹配耗时。读图、缩放、外部校验和写盘均在计时外。12 组并发，每次求解单线程。按 wisetree、blackhole、cat、colorful 的顺序，三轮分别绑定逻辑处理器 0/2/4/6、8/10/12/14、16/18/20/22。同图同轮五个版本轮换顺序，在同一核上计时。核型和并发负载会影响单次结果，配对比较见各档 paired.csv。elapsed_s 为求解秒数，process_cpu_s 为进程 CPU 时间。

[核验程序](code/verify.rs) 使用完整 Kobify 求解参考匹配，逐边检查对偶可行性，验证匹配边取等号、总代价等于对偶值。正式记录逐条与参考值比较。编译后可在 Windows 的仓库根目录独立核验。

```powershell
Push-Location target/ablation/single-module
./runtime/verify.exe
Pop-Location
```
