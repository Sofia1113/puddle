<p align="center">
  <img src="assets/AppIcon.png" alt="浮鸭 Puddle 图标" width="112" />
</p>

<h1 align="center">浮鸭 Puddle</h1>

<p align="center">
  面向 macOS 的原生 <strong>Liquid Glass</strong> 剪贴板管理器，基于 <strong>Rust + GPUI</strong> 构建。
</p>

<p align="center">
  <a href="https://github.com/Sofia1113/puddle/releases/latest">
    <img src="https://img.shields.io/github/v/release/Sofia1113/puddle?style=flat-square&label=macOS%20Release" alt="Latest Release" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-blue?style=flat-square" alt="MIT License" />
  </a>
  <img src="https://img.shields.io/badge/Platform-macOS%20(Apple%20Silicon)-000000?style=flat-square&logo=apple" alt="macOS Apple Silicon" />
  <img src="https://img.shields.io/badge/Built%20with-Rust%20%2B%20GPUI-orange?style=flat-square&logo=rust" alt="Rust + GPUI" />
</p>

---

## 界面预览

### 主窗口 · 浅色晶透（冰川蓝主题）
<img src="docs/screenshots/main-light.png" alt="主窗口 · 浅色晶透（冰川蓝主题）" />

### 主窗口 · 深色曜石（极光紫主题）
<img src="docs/screenshots/main-dark.png" alt="主窗口 · 深色曜石（极光紫主题）" />

### 偏好设置 · 液态玻璃与外观定制
<img src="docs/screenshots/settings-light.png" alt="偏好设置 · 液态玻璃与外观定制" />

---

## 下载与安装（macOS）

前往 [GitHub Releases](https://github.com/Sofia1113/puddle/releases/latest) 下载最新的 macOS 安装包（`Puddle-v0.1.0-macos-arm64.dmg` 或 `Puddle-v0.1.0-macos-arm64.zip`）：

1. 打开 `.dmg` 文件，将 **Puddle.app** 拖入 `Applications`（应用程序）文件夹（或解压 `.zip` 后移入 `Applications`）。
2. 由于当前安装包使用 ad-hoc 签名（未经过 Apple 公证），首次打开如提示「无法验证开发者」，请右键点击 `Puddle.app` 选择「打开」，或在终端执行：
   ```bash
   xattr -dr com.apple.quarantine /Applications/Puddle.app
   ```
3. 如需全局快捷键与直接粘贴功能，请在 **系统设置 → 隐私与安全性 → 辅助功能** 中允许 `浮鸭 Puddle`。

---

## 核心特性

- **主题色联动液态玻璃（Liquid Glass）**
  基于 macOS 原生 `NSVisualEffectView` 背景实时模糊与 `tinted_glass` 混色材质，支持 **浅色晶透 / 深色曜石 / 跟随系统** 三种外观模式，以及 **冰川蓝、极光紫、珊瑚玫、琥珀金、翡翠青、石墨灰** 6 套主题色，整窗玻璃底色、侧边栏、卡片与 1px 顶部高光均随主题色实时透色。
- **无感浮动快速选单（`⇧⌘V`）**
  以 macOS `NonactivatingPanel` 悬浮面板在当前屏幕或光标处即时弹出，不抢占前台焦点、不切换全屏 Space；支持实时搜索、`Tab` 循环筛选类型、`⌘1`–`⌘7` 瞬时粘贴、`⇧↵` 纯文本粘贴以及 `Space` / `⌘Y` 侧边预览气泡。
- **三栏剪贴板历史主窗口（`⇧⌘M`）**
  左侧智能分组与类型筛选（全部记录、置顶、常用片段、文本、图片、代码、链接、颜色、文件）与一键暂停监听；中间历史卡片流；右侧高清预览、来源应用/使用次数元信息与快捷操作栏。
- **轻量高性能与本地隐私优先**
  纯 Rust + GPUI 原生渲染，无 Electron / WebView 负担；所有数据仅保存在本地 `~/Library/Application Support/Puddle/history.sqlite3`（图片缩略图存同目录 `images/`），自动跳过密码管理器敏感项与临时剪贴板，支持按 Bundle ID 配置忽略应用名单。
- **独立偏好设置（`⌘,`）**
  支持开机自启动、菜单栏图标与程序坞图标显隐、自定义全局快捷键录制、默认纯文本粘贴模式与最大保留条数设置。

---

## 常用快捷键

| 快捷键 | 功能 |
| --- | --- |
| `⇧⌘V`（可自定义） | 呼出 / 隐藏无感浮动快速选单 |
| `⇧⌘M`（可自定义） | 打开三栏剪贴板主窗口 |
| `⌘,` | 打开偏好设置 |
| `↵` | 粘贴选中项 |
| `⇧↵` | 以纯文本格式粘贴 |
| `⌘1` – `⌘7` | 快速选择前 7 条记录 |
| `Space` / `⌘Y` | 展开或收起快速选单侧边预览气泡 |
| `Tab` | 在快速选单中循环切换内容类型筛选 |
| `⌘P` | 置顶 / 取消置顶选中项 |
| `⌘⌫` | 删除选中项 |
| 点击窗口外部 | 自动关闭快速选单 |

---

## 从源码构建

环境要求：macOS（Apple Silicon / Intel）与 Rust 工具链（`rust-toolchain.toml` 自动管理）。

```bash
git clone https://github.com/Sofia1113/puddle.git
cd puddle

# 运行单元测试与键盘流集成测试
cargo test

# 编译并打包 dist/Puddle.app（含 ad-hoc 签名）
./scripts/package.sh

# 启动应用
open dist/Puddle.app
```

> 提示：可通过环境变量 `PUDDLE_DATA_DIR` 指定自定义数据目录（便于开发或测试隔离）。

---

## 开源协议

本项目基于 [MIT License](LICENSE) 开源，欢迎自由使用、修改与分发。
