# Kobify 实验报告材料

先看 latex/main.pdf。编辑 latex/main.tex 开头的信息字段，填写标注的待补内容，并核对个人分工、AI 参与、引用和图片来源。将 \guidestrue 改成 \guidesfalse 可隐藏提示，\platesfalse 可关闭附录。提交前核对报告和 PPT 的成员分工与贡献比例。课堂安排按 10 分钟展示、5 分钟提问准备。

## 编译

保留 latex 与 picture 的相对位置。在 latex 目录执行两次 xelatex main.tex，或用 Tectonic 编译。在线编辑时只需上传 main.tex 和 picture 文件夹到同一层，编译器选 XeLaTeX。

## 素材与证据

- picture 目录中的 19 张 PNG 均由 Computer Use 采集，只裁去无关窗口区域。图内没有添加标题。原始截图采用有损压缩，PNG 仅用于排版，不适合验证像素守恒。
- 01 至 04 是 Obamify KM Lab 的最终画面。15 至 17 是三张源图的播放起点，19 是播放中间帧。18 是 VS Code 预览的目标原图，求解器使用居中裁剪后的目标。
- 视觉演示均选择 optimized KM (exact)，边长 256，目标为 evidence/manba.jpg。cat、colorful、wisetree 对应仓库 presets 子目录中的 source.png。01 至 03 使用 P=13，04 为 cat、P=40。程序会放大显示，因此截图像素尺寸与求解边长不同。
- 05 至 14 是 VS Code 的源码截图。key_codes 中同名 Rust 片段首行注明源码位置，片段不可独立编译。源码及 MIT 许可见 https://github.com/Petrichor-16/Kobify/tree/c1cdd991d7626d85bb875d30aa70fff422f97cab 。
- xlsx 工作簿按文件名、图注、章节、来源和 LaTeX 标签索引。presets 和 src 路径相对于 Kobify 仓库，其他材料路径相对于 materials。
- evidence/kobe_runs.csv 中 64×64 的 12 行只用于加速对照。末尾 160×160 的 3 行是历史补充计时，不参与本次展示。check.txt 是回归测试记录。
- 若 materials 和 Kobify 在同一目录下，进入 Kobify 后运行以下两行。第二行的目标文件路径显示在输出的首列。

```powershell
cargo run --locked --release --bin measure -- --check
cargo run --locked --release --bin measure -- "cat+../materials/evidence/manba.jpg,64,13,3,four"
```

仅供小组整理报告使用。对外发布前核实目标图授权。
