<div align="center">

<img src="data/icons/hicolor/512x512/apps/io.github.pzwt4cc.mithril-viewer.png" alt="Логотип Mithril Viewer" width="140">

# Mithril Viewer

**Быстрый и минималистичный просмотрщик изображений для Linux.**
Работает на Wayland и X11 — как в тайловых WM (Hyprland, Sway, Niri, i3), так и в DE (GNOME, KDE Plasma, XFCE).

![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/Rust-orange.svg)
![Platform](https://img.shields.io/badge/platform-Linux-lightgrey.svg)
![Wayland and X11](https://img.shields.io/badge/Wayland%20%7C%20X11-supported-success.svg)

[English](README.md) · Русский · [简体中文](README.zh.md)

</div>

---

## Скриншоты

|            Тёмная тема (главный экран)            |               Светлая тема (просмотр)                |              Нейтральная тема (фото + свойства)              |
| :-----------------------------------------------: | :--------------------------------------------------: | :----------------------------------------------------------: |
| ![Тёмная тема](assets/screenshots/start-dark.png) | ![Светлая тема](assets/screenshots/viewer-light.png) | ![Нейтральная тема](assets/screenshots/gif-info-neutral.png) |

## Возможности

- **Форматы:** PNG, APNG, JPEG, GIF, WebP (включая анимацию), BMP, SVG, AVIF, ICO, TIFF, QOI
- **Скорость:** GPU-рендеринг, зум под курсором, перетаскивание, предзагрузка соседних файлов
- **Быстрые правки:** поворот, отражение, обрезка — сохраняется копия, оригинал не затрагивается
- **Внешний вид:** тёмная, нейтральная и светлая темы, прозрачность окна, 7 языков (RU, EN, UK, DE, FR, ES, ZH)
- **Интеграция:** drag & drop, буфер обмена, печать (Portal / CUPS), удаление в корзину или навсегда, установка на обои (Portal, Hyprland, Sway, swww/awww, feh, KDE Plasma, GNOME)

## Установка

### AppImage / готовый бинарник

Скачай `.AppImage` или `.tar.gz` (`x86_64` / `aarch64`) со страницы [GitHub Releases](https://github.com/pzwt4cc/mithril-viewer/releases):

```sh
chmod +x Mithril-Viewer-*.AppImage
./Mithril-Viewer-*.AppImage
```

### Arch Linux (`makepkg`)

Локальная сборка и установка из [`packaging/arch/PKGBUILD`](packaging/arch/PKGBUILD) (требуется `base-devel`):

```sh
git clone https://github.com/pzwt4cc/mithril-viewer.git
cd mithril-viewer/packaging/arch
makepkg -si
```

Пакет называется `mithril-viewer-git` и собирается из последних исходников Git.

### Void Linux (`xbps-src`)

Шаблон и инструкция (`glibc` / `musl`): [`packaging/void/README.md`](packaging/void/README.md).

### Сборка из исходников

Нужен Rust 1.85+ (edition 2024) и системные библиотеки (`dav1d`, `libglvnd`, `libxkbcommon`, `wayland`, `libx11`, `fontconfig`).

```sh
git clone https://github.com/pzwt4cc/mithril-viewer.git
cd mithril-viewer
cargo build --release
```

<details>
<summary>Опционально: установить в систему (меню и «Открыть с помощью»)</summary>

```sh
sudo install -Dm755 target/release/mithril-viewer /usr/local/bin/mithril-viewer
sudo install -Dm644 data/io.github.pzwt4cc.mithril-viewer.desktop /usr/local/share/applications/io.github.pzwt4cc.mithril-viewer.desktop
sudo install -Dm644 data/io.github.pzwt4cc.mithril-viewer.metainfo.xml /usr/local/share/metainfo/io.github.pzwt4cc.mithril-viewer.metainfo.xml
sudo cp -r data/icons/hicolor /usr/local/share/icons/
sudo gtk-update-icon-cache -f /usr/local/share/icons/hicolor 2>/dev/null || true
```

</details>

## Горячие клавиши

| Клавиша / Жест                                     | Действие                                  |
| -------------------------------------------------- | ----------------------------------------- |
| `←` / `→`, `PageUp` / `PageDown`, свайп 2 пальцами | Предыдущее / следующее изображение        |
| Колесо мыши, `Ctrl`+скролл, `+` / `-`, пинч        | Зум                                       |
| Двойной клик / двойной тап                         | Переключить зум (вписать / 1:1+)          |
| Перетаскивание, скролл 2 пальцами (при зуме)       | Панорамирование                           |
| `0`                                                | Сбросить зум                              |
| `R` / `Shift+R`, круговой жест 2 пальцами          | Повернуть по часовой / против             |
| `Ctrl+R` / `Ctrl+Shift+R`                          | Отразить по горизонтали / вертикали       |
| `C`                                                | Обрезка (`Enter` применить, `Esc` отмена) |
| `F11`                                              | Полный экран                              |
| `I`                                                | Панель свойств                            |
| `Alt`                                              | Скрыть / показать верхнюю шапку           |
| `Ctrl+C`                                           | Скопировать в буфер обмена                |
| `Ctrl+P`                                           | Печать                                    |
| `Delete`                                           | Удалить изображение                       |
| `Esc`                                              | Закрыть меню / отменить обрезку / выйти   |

ПКМ — контекстное меню, `⋯` в правом верхнем углу — настройки.

## Лицензия

MIT — см. [`LICENSE`](LICENSE).
Встроенный шрифт [Inter](https://rsms.me/inter/): SIL OFL 1.1 — см. [`assets/fonts/OFL.txt`](assets/fonts/OFL.txt).

Разработка и поддержка — [pzwt4cc](https://github.com/pzwt4cc) с использованием ИИ-инструментов.
