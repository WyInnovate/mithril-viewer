<div align="center">

<img src="data/icons/hicolor/512x512/apps/io.github.pzwt4cc.mithril-viewer.png" alt="Mithril Viewer logo" width="140">

# Mithril Viewer

**A fast, minimal image viewer for Linux.**
Works on Wayland and X11 — both tiling WMs (Hyprland, Sway, Niri, i3) and desktop environments (GNOME, KDE Plasma, XFCE).

![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/Rust-orange.svg)
![Platform](https://img.shields.io/badge/platform-Linux-lightgrey.svg)
![Wayland and X11](https://img.shields.io/badge/Wayland%20%7C%20X11-supported-success.svg)

English · [Русский](README.ru.md) · [简体中文](README.zh.md)

</div>

---

## Screenshots

|                   Dark theme (start screen)                   |                      Light theme (viewer)                      |                       Neutral theme (photo + info panel)                       |
| :-----------------------------------------------------------: | :------------------------------------------------------------: | :----------------------------------------------------------------------------: |
| ![Dark theme start screen](assets/screenshots/start-dark.png) | ![Light theme image view](assets/screenshots/viewer-light.png) | ![Neutral theme photo and info panel](assets/screenshots/gif-info-neutral.png) |

## Features

- **Formats:** PNG, APNG, JPEG, GIF, WebP (animated), BMP, SVG, AVIF, ICO, TIFF, QOI
- **Performance:** GPU-accelerated rendering, cursor-centered zoom, drag to pan, neighbor preloading
- **Quick edits:** rotate, flip, visual crop — always saved as a copy, originals stay untouched
- **Appearance:** dark, neutral, and light themes, adjustable opacity, 7 languages (EN, RU, UK, DE, FR, ES, ZH)
- **System integration:** drag & drop, clipboard, printing (Portal / CUPS), trash/delete, set as wallpaper (Portal, Hyprland, Sway, swww/awww, feh, KDE Plasma, GNOME)

## Installation

### AppImage / Portable binary

Download `.AppImage` or `.tar.gz` (`x86_64` / `aarch64`) from [GitHub Releases](https://github.com/pzwt4cc/mithril-viewer/releases):

```sh
chmod +x Mithril-Viewer-*.AppImage
./Mithril-Viewer-*.AppImage
```

### Arch Linux (`makepkg`)

Build and install the package locally from [`packaging/arch/PKGBUILD`](packaging/arch/PKGBUILD) (requires `base-devel`):

```sh
git clone https://github.com/pzwt4cc/mithril-viewer.git
cd mithril-viewer/packaging/arch
makepkg -si
```

The package is named `mithril-viewer-git` and builds from the latest Git source.

### Void Linux (`xbps-src`)

Template and instructions (`glibc` / `musl`): [`packaging/void/README.md`](packaging/void/README.md).

### Build from source

Requires Rust 1.85+ (edition 2024) and runtime libraries (`dav1d`, `libglvnd`, `libxkbcommon`, `wayland`, `libx11`, `fontconfig`).

```sh
git clone https://github.com/pzwt4cc/mithril-viewer.git
cd mithril-viewer
cargo build --release
```

<details>
<summary>Optional: install system-wide (app menu & "Open with")</summary>

```sh
sudo install -Dm755 target/release/mithril-viewer /usr/local/bin/mithril-viewer
sudo install -Dm644 data/io.github.pzwt4cc.mithril-viewer.desktop /usr/local/share/applications/io.github.pzwt4cc.mithril-viewer.desktop
sudo install -Dm644 data/io.github.pzwt4cc.mithril-viewer.metainfo.xml /usr/local/share/metainfo/io.github.pzwt4cc.mithril-viewer.metainfo.xml
sudo cp -r data/icons/hicolor /usr/local/share/icons/
sudo gtk-update-icon-cache -f /usr/local/share/icons/hicolor 2>/dev/null || true
```

</details>

## Shortcuts

| Key / Gesture                                    | Action                               |
| ------------------------------------------------ | ------------------------------------ |
| `←` / `→`, `PageUp` / `PageDown`, 2-finger swipe | Previous / next image                |
| Mouse wheel, `Ctrl`+scroll, `+` / `-`, pinch     | Zoom                                 |
| Double-click / double-tap                        | Toggle fit / 1:1+ zoom               |
| Drag, 2-finger scroll (when zoomed)              | Pan                                  |
| `0`                                              | Reset zoom                           |
| `R` / `Shift+R`, 2-finger rotate                 | Rotate clockwise / counter-clockwise |
| `Ctrl+R` / `Ctrl+Shift+R`                        | Flip horizontally / vertically       |
| `C`                                              | Crop (`Enter` apply, `Esc` cancel)   |
| `F11`                                            | Fullscreen                           |
| `I`                                              | Toggle info panel                    |
| `Alt`                                            | Show / hide top bar                  |
| `Ctrl+C`                                         | Copy to clipboard                    |
| `Ctrl+P`                                         | Print                                |
| `Delete`                                         | Delete image                         |
| `Esc`                                            | Close menu / cancel crop / quit      |

Right-click for the context menu, or click `⋯` in the top-right corner for settings.

## License

MIT License — see [`LICENSE`](LICENSE).
Bundled [Inter](https://rsms.me/inter/) font: SIL OFL 1.1 — see [`assets/fonts/OFL.txt`](assets/fonts/OFL.txt).

Developed and maintained by [pzwt4cc](https://github.com/pzwt4cc) with AI-assisted tooling.
