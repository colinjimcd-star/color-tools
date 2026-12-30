# TODO

改布局只动 `docs/ui-layout.html`。

## 批次 0 — 骨架

- [x] `cargo init`，加入 `eframe`
- [x] 窗口标题 Color Tools，默认深色
- [x] 无边框窗口 + 右上角窗口按钮
- [x] 主题切换图标
- [x] 应用 / exe 图标
- [x] 左侧 `SidePanel`：色系 / 配色方案
- [x] 中央页面可切换
- [x] `cargo run` 能打开窗口

## 批次 1 — 色系

- [x] `ColorEntry { code, name, hex }`
- [x] `assets/colors/` PANTONE / RAL / MUNSELL / NCS 全量公开数据集
- [x] 色系切换 + 色块网格（色号在色块下）
- [x] 点击色块 → 详情（色号 / HEX / RGB / HSL）
- [x] 复制 HEX
- [x] 色号 / 名称筛选（全量数据必需）

## 批次 2 — 配色方案

- [x] HEX 输入（`#RGB` / `#RRGGBB`），非法时提示
- [x] 互补色、类似色（±30°）、三元色（±120°）
- [x] 9 档色阶（亮→暗）
- [x] 结果色块可点进同一套详情弹窗

## 功能扩展

- [x] 对色：CIEDE2000 最近官方色号
- [x] 屏幕取色
- [x] 多格式复制（HEX / CSS / Swift / Android）
- [x] WCAG 对比度
- [x] 本机收藏
- [x] 收藏分组（横向列表 / 新建删除 / 移动）
- [x] HSL 滑条微调
- [x] 跨色系互查（按官方色号）
- [x] 图片主色提取
- [x] 色盲模拟
- [x] Ctrl+F 跳转配色方案并输入 HEX

## 批次 3 — 对齐线框

- [ ] 对照改过的 `docs/ui-layout.html` 调侧栏宽、色块尺寸、间距、弹窗
- [ ] （可选）关系色 / 色阶一键复制

## 不做（除非另说）

- 账号 / 云同步
