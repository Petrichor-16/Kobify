# Kobify

把一张图的像素重新排列，让它看起来像另一张图。每个源像素只用一次。**Kobify** 取自 Kobe 和 Obamify，目标是让任意图片都能“牢大化”。

这是基于 [Spu7Nix/obamify](https://github.com/Spu7Nix/obamify) 的算法课程项目。当前桌面版沿用原作的默认目标和程序名，使用自定义目标时请自行选择图片。仓库没有捆绑科比照片。

## 在 Windows 上运行

安装 Rust 和对应的本机链接工具。开发时使用 Rust 1.85.1、Windows x64 GNU 工具链。首次构建需要下载依赖。

```powershell
git clone https://github.com/Petrichor-16/Kobify.git
cd Kobify
cargo run --locked --release --bin obamify
```

点击 **obamify new image**，选择源图。展开 **advanced settings**，通过 **choose custom target image** 选择目标。建议从边长 64、距离权重 13、**optimized KM (exact)** 开始。点击 **start!**，完成后点击 **play transformation**。若只想跑示例，可直接选择 [cat](presets/cat/source.png) 并保留默认目标。

## 为什么能减少计算

原始 KM 在所有像素之间寻找最小费用完美匹配。我们从少量候选边开始，用竞价预估价格，再用堆优化的 KM 完成匹配。如果候选图外仍有违反对偶约束的边，就补边并重新增广。最终检查覆盖整个问题，空间下界用于跳过可以证明安全的边。

[算法、证明与复杂度](docs/algorithm.md) · [开发日志](CHANGELOG.md) · [实验记录与复现](experiments/README.md) · [相对原版的代码差异](https://github.com/Petrichor-16/Kobify/compare/8349b1217523794a3ee986e591a6902dc0814443...main)

| 目录 | 内容 |
| --- | --- |
| [src/app/calculate](src/app/calculate) | 原始代价函数、基线 KM、[稀疏求解器](src/app/calculate/sparse_km.rs) |
| [src/bin/measure.rs](src/bin/measure.rs) | 正确性检查与无预览计时 |
| [src/app](src/app) 和 [src/shaders](src/shaders) | 桌面交互、进度、动画与渲染 |
| [presets](presets) 和 [assets](assets) | 上游预设与程序图标 |
| [experiments](experiments) | 历史原型、两轮实验数据、测试日志和复算脚本 |

## 来源与许可

原作及其像素匹配模型、桌面界面、预设和原始算法来自 [Spu7Nix/obamify 的 ade93e2](https://github.com/Spu7Nix/obamify/tree/ade93e2f7e02942f7eac0e5dbf0b17b4f2544904)，保留 [MIT 许可](LICENSE)。首个提交仅收录桌面基线所需文件，未引入上游部署工作流。

小组确定优化方向、筛选方案、试用自定义图片并反馈进度停顿。Codex 参与算法探索、Rust 实现、调参、实验脚本和文档整理，外部 AI 参与反例设计及审查。KM、竞价和对偶理论均为已有方法。
