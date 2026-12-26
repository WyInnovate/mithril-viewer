<div align="center">

<img src="data/icons/hicolor/512x512/apps/io.github.pzwt4cc.mithril-viewer.png" alt="Mithril Viewer 标志" width="140">

# Mithril Viewer

**一款快速、极简的 Linux 图片查看器。**
支持 Wayland 和 X11 —— 无论在平铺窗口管理器（Hyprland、Sway、Niri、i3）还是桌面环境（GNOME、KDE Plasma、XFCE）中都能流畅使用。

![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/Rust-orange.svg)
![Platform](https://img.shields.io/badge/platform-Linux-lightgrey.svg)
![Wayland and X11](https://img.shields.io/badge/Wayland%20%7C%20X11-supported-success.svg)

[English](README.md) · [Русский](README.ru.md) · 简体中文

</div>

---

## 截图

|         深色主题（起始界面）         |           浅色主题（查看图片）           |          中性主题（照片 + 属性面板）           |
| :---------------------------------: | :-------------------------------------: | :-------------------------------------------: |
| ![深色主题起始界面](assets/screenshots/start-dark.png) | ![浅色主题图片查看](assets/screenshots/viewer-light.png) | ![中性主题照片与属性面板](assets/screenshots/gif-info-neutral.png) |

## 功能特性

- **格式：** PNG、APNG、JPEG、GIF、WebP（支持动图）、BMP、SVG、AVIF、ICO、TIFF、QOI
- **性能：** GPU 加速渲染、以光标为中心的缩放、拖拽平移、相邻图片预加载
- **快速编辑：** 旋转、翻转、可视化裁剪 —— 始终另存为副本，不改动原文件
- **外观：** 深色、中性、浅色主题，可调窗口不透明度，7 种语言（EN、RU、UK、DE、FR、ES、ZH）
- **系统集成：** 拖放、剪贴板、打印（Portal / CUPS）、移到回收站/删除、设为壁纸（Portal、Hyprland、Sway、swww/awww、feh、KDE Plasma、GNOME）

## 安装

### AppImage / 便携版二进制

从 [GitHub Releases](https://github.com/pzwt4cc/mithril-viewer/releases) 下载 `.AppImage` 或 `.tar.gz`（`x86_64` / `aarch64`）：

```sh
chmod +x Mithril-Viewer-*.AppImage
./Mithril-Viewer-*.AppImage
```

### Arch Linux（`makepkg`）

使用 [`packaging/arch/PKGBUILD`](packaging/arch/PKGBUILD) 在本地构建并安装（需要 `base-devel`）：

```sh
git clone https://github.com/pzwt4cc/mithril-viewer.git
cd mithril-viewer/packaging/arch
makepkg -si
```

软件包名为 `mithril-viewer-git`，构建时会拉取最新的 Git 源码。

### Void Linux（`xbps-src`）

模板与说明（`glibc` / `musl`）：[`packaging/void/README.md`](packaging/void/README.md)。

### 从源码构建

需要 Rust 1.85+（edition 2024）以及运行时库（`dav1d`、`libglvnd`、`libxkbcommon`、`wayland`、`libx11`、`fontconfig`）。

```sh
git clone https://github.com/pzwt4cc/mithril-viewer.git
cd mithril-viewer
cargo build --release
```

<details>
<summary>可选：安装到系统（应用菜单与“打开方式”）</summary>

```sh
sudo install -Dm755 target/release/mithril-viewer /usr/local/bin/mithril-viewer
sudo install -Dm644 data/io.github.pzwt4cc.mithril-viewer.desktop /usr/local/share/applications/io.github.pzwt4cc.mithril-viewer.desktop
sudo install -Dm644 data/io.github.pzwt4cc.mithril-viewer.metainfo.xml /usr/local/share/metainfo/io.github.pzwt4cc.mithril-viewer.metainfo.xml
sudo cp -r data/icons/hicolor /usr/local/share/icons/
sudo gtk-update-icon-cache -f /usr/local/share/icons/hicolor 2>/dev/null || true
```

</details>

## 快捷键

| 按键 / 手势                               | 操作                         |
| ----------------------------------------- | ---------------------------- |
| `←` / `→`、`PageUp` / `PageDown`、双指滑动 | 上一张 / 下一张图片          |
| 鼠标滚轮、`Ctrl`+滚动、`+` / `-`、双指捏合 | 缩放                         |
| 双击 / 双指轻点                            | 切换 适应窗口 / 1:1 以上缩放 |
| 拖拽、双指滚动（放大后）                   | 平移                         |
| `0`                                       | 重置缩放                     |
| `R` / `Shift+R`、双指旋转                  | 顺时针 / 逆时针旋转          |
| `Ctrl+R` / `Ctrl+Shift+R`                 | 水平 / 垂直翻转              |
| `C`                                       | 裁剪（`Enter` 应用，`Esc` 取消） |
| `F11`                                     | 全屏                         |
| `I`                                       | 切换属性面板                 |
| `Alt`                                     | 显示 / 隐藏顶部栏            |
| `Ctrl+C`                                  | 复制到剪贴板                 |
| `Ctrl+P`                                  | 打印                         |
| `Delete`                                  | 删除图片                     |
| `Esc`                                     | 关闭菜单 / 取消裁剪 / 退出   |

右键打开上下文菜单，或点击右上角的 `⋯` 打开设置。

## 许可证

MIT 许可证 —— 见 [`LICENSE`](LICENSE)。
内置的 [Inter](https://rsms.me/inter/) 字体：SIL OFL 1.1 —— 见 [`assets/fonts/OFL.txt`](assets/fonts/OFL.txt)。

由 [pzwt4cc](https://github.com/pzwt4cc) 开发与维护，使用 AI 辅助工具。
