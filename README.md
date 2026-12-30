# Color Tools

桌面端颜色工具（Rust + egui）。侧栏切换 **色系** 与 **配色方案**。

## 构建

### 依赖

- [Rust](https://rustup.rs/)（edition 2021，`cargo` / `rustc` 1.73+）
- Windows 链接器，三选一：
  - **MSVC**：Visual Studio / Build Tools 的 C++ 工作负载（`link.exe`）
  - **GNU**：MinGW-w64（`dlltool.exe`）
  - **gnullvm**（本仓库默认遇到的情况）：LLVM-MinGW，且 `x86_64-w64-mingw32-clang` 在 PATH 中

查看当前 toolchain：

```bat
rustup show
```

若是 `x86_64-pc-windows-gnullvm`，安装链接器并确认能找到 clang：

```bat
winget install --id MartinStorsjo.LLVM-MinGW.UCRT -e
where x86_64-w64-mingw32-clang
```

WinGet 安装后 clang 可能不在 PATH。可把包目录下的 `bin` 加进 PATH，或直接用仓库脚本（会自动查找该 clang）：

```bat
powershell -File scripts\run.ps1
```

`.cargo/config.toml` 已为 gnullvm 指定 `linker = "x86_64-w64-mingw32-clang"`。若改用 MSVC / GNU toolchain，这条配置会被忽略。

色库 JSON 已提交在 `assets/colors/`，日常构建不需要 Python。只有要重建色库时才需要 Python 3。

### 命令

```bat
cargo build
cargo run
cargo test
cargo build --release
```

- Debug 产物：`target\debug\color-tools.exe`
- Release 产物：`target\release\color-tools.exe`

`cargo` 不在 PATH 时，可先执行 `set PATH=%USERPROFILE%\.cargo\bin;%PATH%`。

清理编译缓存（与 `ps-tools` 的 `clean_build.bat` 相同用法）：

```bat
clean_build.bat
clean_build.bat debug
clean_build.bat all
power shell 或 vscod的终端中
.\clean_build.bat all
```

- 双击或无参数运行：交互菜单（默认只清 `target\debug`）
- `debug`：只删 `target\debug`，保留 release
- `all`：删掉整个 `target`
- 菜单选项 3：先把 `target\release\color-tools.exe` 复制到仓库根目录，再清全部 `target`

### 重建色库（可选）

原始文件放在 `assets/vendor/`（已 gitignore），然后：

```bat
python scripts\build_colors.py
```

会覆盖 `assets/colors/{pantone,ral,ncs,munsell}.json`。色值在编译期 `include_str!` 打进二进制，改 JSON 后需重新 `cargo build`。

## 功能

### 色系

点开色系后网格显示颜色，色号在色块下方；点击弹出详情（色号 / 名称 / HEX / RGB / HSL），可复制 HEX。工具栏可按色号或名称筛选。

| 色系 | 条数 | 数据 |
| --- | --- | --- |
| PANTONE | 3652 | FHI 色号+名称 + Pantone C 涂层 |
| RAL | 215 | RAL Classic 全套 |
| MUNSELL | 2745 | RIT 1943 renotation（sRGB） |
| NCS | 1949 | NCS Atlas 色号 |

### 配色方案

输入 HEX（`#RGB` / `#RRGGBB`）或拖动 HSL 滑条后给出：

1. 互补色（色相 +180°）、类似色（±30°）、三元色（±120°）
2. 9 档明度色阶

结果色块同样可点进详情。HEX 旁可屏幕取色。可开红色盲 / 绿色盲 / 蓝色盲预览。`Ctrl+F` 跳到本页并弹出 HEX 输入框。

### 对色

输入 HEX、取色，或搜索官方色号。按 CIEDE2000 在四个色系中各给出最接近的 3 个官方色号（ΔE00）。从色号进入时，另列其他三个色系的对照。

### 图片

打开 PNG / JPG / BMP，提取约 6 个主色。可看详情、对官方色号，或送去配色方案。

### 对比度

前景 / 背景 HEX，预览文字并给出 WCAG 正文与大号文字的 AA / AAA。

### 收藏

详情弹窗点「收藏」时选择分组。收藏页分组为横向可滑动列表，右侧 + 新建、− 删除；从收藏打开详情可移动分组。数据保存在本机 `%APPDATA%\color-tools\favorites.json`。

### 多格式复制

详情中可复制 HEX、`rgb()`、CSS、Swift `UIColor`、Android `parseColor`。

### 屏幕取色

配色 / 对色 / 对比度页点「取色」，在屏幕任意位置单击取样，Esc 取消。

## 界面

无系统标题栏，右上角自绘最小化 / 最大化 / 关闭。左下角图标切换深浅色。窗口与 exe 使用 `assets/icon.png` / `assets/icon.ico`。

布局线框：[`docs/ui-layout.html`](docs/ui-layout.html)。批次 3 再按你改过的线框微调间距。

## 分批

| 批次 | 状态 |
| --- | --- |
| 0 骨架 | 完成 |
| 1 色系 | 完成 |
| 2 配色 | 完成 |
| 3 对齐线框 | 未开始 |

任务勾选见 [`TODO.md`](TODO.md)。

## 技术

- Rust 2021、`eframe` 0.31 / `egui`
- 色库：`assets/colors/*.json`，编译期 `include_str!`
- HEX ↔ RGB ↔ HSL 自写
