<p align="center"><img src="crates/app/assets/brand/arke.svg" width="96" alt="Mulan logo"></p>

<h1 align="center">木栏 · Mulan</h1>

木栏是由 daxiaamu 独立维护的 [Arke](https://github.com/Koimsurai/Arke) 修改版，主要调整了收藏栏位置、文件拖放和标签页操作。

[下载木栏 Windows x64 版](https://github.com/daxiaamu/Arke/releases/latest) · [构建状态](https://github.com/daxiaamu/Arke/actions/workflows/favorites.yml) · [反馈问题](https://github.com/daxiaamu/Arke/issues)

<details>
<summary>English · Mulan changes and installation</summary>

Mulan is an independent modification of [Arke](https://github.com/Koimsurai/Arke) maintained by daxiaamu. Modified on 2026-12-25. [Download Mulan for Windows x64](https://github.com/daxiaamu/Arke/releases/latest) · [Report an issue](https://github.com/daxiaamu/Arke/issues)

The screenshots compare Arke on the left with Mulan on the right.

- **Favorites bar.** Favorites sit above the tabs by default. The address bar stays in each pane. Switch off the bar in Settings → Sidebar and Home to put favorites back in the sidebar.
- **Tabs.** The active tab joins the page. Inactive tabs have a fill and an outline open toward the page, in both layouts. Switching tabs no longer slides a highlight across them. Ctrl-clicking an already open favorite reuses its tab without flashing.
- **New tab.** The customizable `new_tab` shortcut follows the same setting as the + button. Opening the current folder and showing the Go to folder box remain separately bindable.
- **Bookmarks.** Drag files and folders to empty space to bookmark them. Drag bookmarks to reorder, right-click to rename or remove, and scroll to reach more. Program icons appear on the bar and in the drag preview. Bookmarks follow moves recorded by Mulan, including undo and redo.
- **Drop targets.** Release over a folder to move files by default, even across drives. Hold Ctrl to copy. Hover for 0.8 seconds to reveal programs and subfolders, then keep dragging to your target. Drop directly on a trusted program to open files with it.
- **Setup and updates.** Mulan has its own Windows identity, installer, profile and signed updates. The former favorites build's settings are copied once, leaving Windows associations and startup choices alone. Executables keep the `arke` prefix for compatibility. The release workflow checks upstream stable releases every six hours.

</details>

## 木栏与原版对比

左图为 [Arke v0.15.0](https://github.com/Koimsurai/Arke/releases/tag/v0.15.0)，右图为 [木栏 v0.15.0.4](https://github.com/daxiaamu/Arke/releases/tag/v0.15.0.4)。每组实机截图使用相同的演示目录、主题和窗口尺寸，隐藏了与对比无关的磁盘和网络列表。点击图片可查看原图。

### 顶部标签 · 浅色

| 原版 Arke · 收藏在左侧 | 木栏 · 收藏栏在标签上方 |
| :---: | :---: |
| [![Arke 顶部标签，收件箱、工具箱、记事本和归档排列在左侧](docs/mulan/arke-top.png)](docs/mulan/arke-top.png) | [![木栏顶部标签，同一组收藏横排在标签上方，旅行计划与文件区连为一体](docs/mulan/mulan-top.png)](docs/mulan/mulan-top.png) |

1. **收藏栏位置**　常用文件夹、文件和程序从左侧移到窗口上方。原版默认使用侧边标签，木栏默认使用顶部标签。已有的布局会保留。地址栏仍在标签下方，分栏时每个窗格各有自己的地址栏。
2. **标签外观**　顶部标签等高，当前标签通过两侧圆弧与页面相连。其余标签有底色和描边，底部朝页面敞开。切换时去掉了滑动的背景色块。
3. **程序图标**　木栏把原版侧栏中的程序图标带到了收藏栏和拖动预览中。图中的 `notepad.exe` 显示记事本自己的图标。

### 侧边标签 · 深色

| 原版 Arke · 收藏和标签共用左栏 | 木栏 · 收藏在上，标签在左 |
| :---: | :---: |
| [![Arke 深色侧边栏，标签排在收藏下方](docs/mulan/arke-side.png)](docs/mulan/arke-side.png) | [![木栏深色侧边栏，旅行计划标签右侧与文件区相连](docs/mulan/mulan-side.png)](docs/mulan/mulan-side.png) |

4. **侧边标签**　收藏栏仍在文件区上方，左侧给标签留出更多空间。标签右侧贴齐页面，当前标签与页面连通，其余标签靠页面的一侧不画边框。
5. **切换收藏位置**　在「设置 → 侧边栏与主页」关闭「收藏栏」，即可恢复左侧收藏。两种布局共用收藏项和自定义名称。
6. **复用已打开的目录**　开启「每个文件夹只开一个标签页」后，按住 Ctrl 点击已经打开的收藏目录，复用对应标签，保持当前页面不变，标签背景也不会闪烁。按 Ctrl+Shift 点击可切换到对应标签。收藏栏和侧边栏都适用。

### 新建标签页 · 自定义快捷键

原版默认的 Ctrl+T 与标签栏的 ＋ 行为一致。下图演示的是**自定义绑定**。两边都将 Ctrl+T 绑定到 `new_tab`，把新标签目标设为「归档」，再从「旅行计划」按一次 Ctrl+T。

| 原版 Arke · 再打开一个「旅行计划」 | 木栏 · 按设置打开「归档」 |
| :---: | :---: |
| [![原版自定义快捷键打开了两个旅行计划标签](docs/mulan/arke-key.png)](docs/mulan/arke-key.png) | [![木栏自定义快捷键打开了归档标签](docs/mulan/mulan-key.png)](docs/mulan/mulan-key.png) |

7. **快捷键与 ＋ 一致**　原版的 `new_tab` 固定打开当前文件夹。木栏的「新建标签页」与 ＋ 共用「设置 → 标签页与窗口 → 打开新标签页时」，可选择主页、当前文件夹、指定文件夹或「前往文件夹」。
8. **独立快捷键**　「在当前文件夹打开新标签页」和「新建标签页：前往文件夹」仍可单独绑定。原有外部程序接口的行为保持不变。

<a id="收藏栏版"></a>

### 收藏栏操作

9. **添加与整理**　点收藏栏左端的 ＋ 收藏当前目录，或把文件和文件夹拖到空白处批量添加，自动跳过重复路径。右键可改显示名称或移除收藏，原文件保持不变。
10. **排序与滚动**　拖动收藏项到另一项的左半边或右半边即可插到前面或后面，拖到末尾空白处可移到最后。超出可见范围时，用滚轮横向滚动，或拖动时停在栏的边缘。
11. **打开和移动**　单击收藏目录在当前标签打开，中键在后台打开。单击文档用关联程序打开。在木栏内移动文件或目录时，收藏及已收藏的子项会跟随实际路径，撤销和重做也会同步。外部移动或没有返回路径记录的操作可能需要手动修正。

### 拖放文件和文件夹

原版跨盘拖到收藏目录时默认复制。在木栏的收藏栏上，**直接松手默认移动文件，悬停约 0.8 秒会展开文件夹**。

把「出发清单.txt」拖到收藏栏的「工具箱」上，**先别松手**。等菜单展开，继续拖到「记事本」上，看到「用“记事本”打开」再松手。记事本会打开清单，原文件仍在「旅行计划」里。

[![操作演示：拖动出发清单.txt，在收藏栏的工具箱上悬停，展开后拖到记事本上松手并打开清单](docs/mulan/favorites-open-with.gif)](docs/mulan/favorites-open-with.gif)

| 拖放动作 | 结果 |
| --- | --- |
| 拖到收藏目录上直接松手 | **移动到该文件夹。** 按住 Ctrl 复制，按住 Shift 移动。若已设置默认复制或来源只允许复制，直接松手会复制。 |
| 拖到同一目录上停留约 **0.8 秒** | 展开程序、快捷方式和子文件夹，当前标签不跳转。继续拖到目标程序上松手即可打开文件，也可以拖进子文件夹。 |
| 拖到程序上，如 `notepad.exe` | 直接用它打开拖入的内容。Windows 支持 `.exe`、`.bat`、`.cmd` 和程序快捷方式 `.lnk`。请只使用可信的程序和脚本。 |

### 安装、迁移与更新

12. **独立安装**　木栏使用独立名称、图标、Windows 应用 ID、安装目录和配置目录。安装时请选择以 `-setup.exe` 结尾的文件。程序和更新文件名保留 `arke` 前缀，兼容旧版更新器。
13. **一次性迁移**　首次启动时，若 `%APPDATA%\Mulan` 尚不存在，木栏会从旧收藏栏版复制设置、收藏、工作区、会话、文件夹视图、标签、暂存架和搜索历史。保留旧配置，跳过原版 Arke 配置。便携模式不导入配置。密码、系统接管记录和开机启动项不迁移。切换开机启动、打开文件夹和 Win+E 时，请先在旧版关闭相应选项，再在木栏中打开。
14. **独立更新**　[自动构建流程](.github/workflows/favorites.yml)每 6 小时检查一次上游稳定版，合并后测试、编译并发布签名更新。合并冲突或测试、构建失败时暂停发布。木栏从本仓库更新，版本号最后一段是木栏修订号。安装在 Program Files 下时，更新可能需要管理员授权。

---

**以下为原版 Arke 的项目介绍。** The links below are for upstream Arke. [Download Mulan here](https://github.com/daxiaamu/Arke/releases/latest).

<p align="center"><b>A file explorer for Windows that never freezes.</b><br>
GPU-rendered, written in Rust, one small exe.</p>

<p align="center">
  <a href="https://github.com/Koimsurai/Arke/releases"><img src="https://img.shields.io/github/v/release/Koimsurai/Arke?label=version&color=c2410c" alt="Latest release"></a>
  <a href="https://github.com/Koimsurai/Arke/stargazers"><img src="https://img.shields.io/github/stars/Koimsurai/Arke?style=flat&label=stars&color=c2410c" alt="GitHub stars"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 and 11">
  <a href="#linux-preview"><img src="https://img.shields.io/badge/Linux-beta-c2410c" alt="Linux beta"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0"></a>
</p>

<p align="center">
  <a href="https://trendshift.io/repositories/358399"><picture><source media="(prefers-color-scheme: dark)" srcset="https://trendshift.io/api/badge/trendshift/repositories/358399/daily?language=Rust&theme=dark"><img src="https://trendshift.io/api/badge/trendshift/repositories/358399/daily?language=Rust" width="250" height="55" alt="Trendshift: #1 Rust repository of the day"></picture></a>
  <a href="https://upstar.dev/r/Koimsurai/Arke"><picture><source media="(prefers-color-scheme: dark)" srcset="https://upstar.dev/badge/Koimsurai/Arke/award/windows-dark.svg"><img src="https://upstar.dev/badge/Koimsurai/Arke/award/windows.svg" width="250" height="55" alt="Upstar, Windows: #1 riser of the week"></picture></a>
</p>

<p align="center"><b>English</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="README.ko.md">한국어</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.webp">
  <img src=".github/assets/hero.webp" alt="Arke showing a folder with the preview pane and its context menu">
</picture>

<div align="center">

### Download

| | x64 | ARM64 |
| --- | --- | --- |
| **Installer** | [arke-setup.exe](https://github.com/Koimsurai/Arke/releases/latest/download/arke-setup.exe) | [arke-arm64-setup.exe](https://github.com/Koimsurai/Arke/releases/latest/download/arke-arm64-setup.exe) |
| **Portable** | [arke.exe](https://github.com/Koimsurai/Arke/releases/latest/download/arke.exe) | [arke-arm64.exe](https://github.com/Koimsurai/Arke/releases/latest/download/arke-arm64.exe) |

Not sure which one? Most PCs are x64. Needs Windows 10 version 1809, Windows Server 2019 or later.

[All releases](https://github.com/Koimsurai/Arke/releases) · [Scoop](#install) · [Linux preview](#linux-preview)

</div>

> [!IMPORTANT]
> Arke is published only here on [GitHub Releases](https://github.com/Koimsurai/Arke/releases) and through the [Scoop bucket](https://github.com/Koimsurai/scoop-bucket), with a mirror on [SourceForge](https://sourceforge.net/projects/arke/). Other download sites aren't run by me, and their files don't match the official releases; `arke-explorer.com` and `github.com/arke-file-explorer` [serve malware](https://github.com/Koimsurai/Arke/issues/1034). Every release lists SHA-256 checksums to check against, and Arke never asks for administrator rights when it first starts.

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>22 s</h3>to copy 20,000 small files<br><sub>File Explorer: 3½ min</sub></td>
    <td align="center" width="25%"><h3>0.2 s</h3>a folder of 20,000 files to the Recycle Bin<br><sub>File Explorer: 22 s</sub></td>
    <td align="center" width="25%"><h3>3 s</h3>to find a file anywhere on C:<br><sub>File Explorer: nothing after 90 s</sub></td>
    <td align="center" width="25%"><h3>0</h3>telemetry, accounts<br>or ads<br><sub>free and open source</sub></td>
  </tr>
</table>

## Why Arke

- **It stays responsive.** Listing, sorting, thumbnails, search and file operations all run off the UI
  thread. An offline network share or a folder with 100,000 files doesn't stop you from scrolling,
  typing or switching tabs.
- **It's quick with files too.** Copies run several files at once, and a whole folder goes to the
  Recycle Bin in one step, however many files it holds.
- **It finds anything, instantly.** Arke keeps a file name index of your local drives, current the
  moment you open it.
- **It's built for many folders at once.** Tabs in a vertical sidebar, workspaces, and two panes that
  browse in sync or compare their contents.
- **It's safe with your system.** Nothing in Windows changes unless you ask for it ([what can change,
  and how it is undone](docs/system-changes.md)). Shell extensions from other programs run in a
  separate process, so a buggy one can't take Arke down.

If Arke is useful to you, a ⭐ on GitHub helps other people find it.

## Features

<table>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/layout-editor-dark.webp"><img src=".github/assets/layout-editor.webp" alt="Dragging the Delete button from the toolbar into the layout editor's bin"></picture><br><b>Layout editor</b><br>Drag the toolbar's buttons and the sidebar's sections right on the window, and hide what you don't use.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/photos-dark.webp"><img src=".github/assets/photos.webp" alt="Scrolling through the Photos view, the months and years beside it"></picture><br><b>Photos view</b><br>Pictures at their own shapes, none cropped, with the months and years beside them.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/split-view-dark.webp"><img src=".github/assets/split-view.webp" alt="A tab split into two panes, details on the left and icons on the right"></picture><br><b>Split view</b><br>Two panes in a tab that browse in sync or compare their contents.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/quick-look-dark.webp"><img src=".github/assets/quick-look.webp" alt="Quick Look showing a Markdown file"></picture><br><b>Quick Look</b><br>Space previews images, camera raw files, PDF, Office, Markdown, code, archives, videos and audio.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/context-menu-dark.webp"><img src=".github/assets/context-menu.webp" alt="Arke's context menu"></picture><br><b>A fast context menu</b><br>Arke's own, with the full Windows menu one click away.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/themes-dark.webp"><img src=".github/assets/themes.webp" alt="Theme and accent color settings, light and dark"></picture><br><b>Your colors</b><br>Light, dark and dark gray themes, accent colors, and a background tint or image.</td>
  </tr>
</table>

- **Search**: as you type, in a folder or the whole computer, with filters for type, size and date, and
  inside files ([search syntax](docs/search.md)).
- **Views**: Details, List, icons, columns and Photos. Each folder remembers its view, sorting, grouping
  and columns.
- **Files**: jobs you can pause one by one, undo and redo, batch rename, and a shelf for collecting
  files.
- **Places**: network shares that fail fast when offline and take many small files at once, OneDrive
  status, phones, SFTP, WebDAV and FTP (experimental), and zip, 7z, tar and RAR archives.
- **Windows**: optionally opens folders instead of File Explorer, and scripts and launchers can talk to
  it ([integration](docs/integration.md)).
- **Keyboard and screen readers**: everything can be reached from the keyboard, every shortcut can be
  changed ([keyboard guide](docs/keyboard.md)), and it works with screen readers (checked with NVDA).

[All features](docs/features.md) · [Questions and known limitations](docs/faq.md) · [All documentation](docs/README.md) · [Changelog](CHANGELOG.md)

## Performance

<p align="center"><img src=".github/assets/responsive.gif" alt="Arke on a folder of 100,000 files: scrolling, reversing the sort and opening search while it lists them, then reporting an offline server while browsing goes on (real time)"></p>

Side by side on the same PC and the same files, each timed from the key press (the timers show real
seconds):

<p align="center"><img src=".github/assets/copy-compare.gif" alt="Copying a folder of 20,011 files (154 MB) into another folder: Arke in 22.2 s, File Explorer in 208.1 s (8× speed; the timers show real seconds)"><br><sub>Copying 20,011 files (154 MB) into another folder · 8× speed</sub></p>

<p align="center"><img src=".github/assets/delete-compare.gif" alt="Sending a folder of 20,011 files to the Recycle Bin: Arke in 0.2 s, File Explorer in 22.0 s (2× speed; the timers show real seconds)"><br><sub>Sending that folder to the Recycle Bin · 2× speed</sub></p>

<p align="center"><img src=".github/assets/search-compare.gif" alt="Searching all of C: for mintty.exe, outside the folders Windows Search indexes: Arke finds it in 3.4 s, File Explorer has no result after 90 s (6× speed; the timers show real seconds)"><br><sub>Finding one file anywhere on C: · 6× speed</sub></p>

| | Arke 0.14 | For comparison |
| --- | --- | --- |
| Copy 20,011 files (154 MB) into another folder | 22.2 s | File Explorer: 208.1 s |
| Send a folder of 20,011 files to the Recycle Bin | 0.2 s | File Explorer: 22.0 s |
| Delete a folder of 20,011 files permanently (Shift+Delete) | 9.1 s | File Explorer: 35.3 s |
| Move 20,000 files into another folder on the same drive | 33.6 s | File Explorer: 82.1 s |
| Extract 10,019 files from a ZIP | 7.7 s | File Explorer: 120.2 s |
| Copy 2,050 small files to a network share‡ | 21.8 s | File Explorer: 85.5 s |
| Copy a 1 GB text log to a network share‡ | 15.8 s | File Explorer: 46.0 s |
| Find one file anywhere on C:\* | 3.4 s | File Explorer: no result after 90 s |
| Open a folder with 1,000,000 files† | 2.5 s, 319 MB | File Pilot 0.8.5: 3.1 s, 667 MB · File Explorer: 5.7 s |
| Index a ReFS drive (1.3 million items) from scratch | 10.2 s | Everything 1.4.1: 118 s |

All on one PC with company-managed antivirus, which slows every program down. With Microsoft Defender
alone the gaps are smaller: [numbers from another PC](docs/benchmarks.md#with-microsoft-defender-alone).<br>
\* Outside the folders Windows Search indexes; inside them, File Explorer is much faster.<br>
† Arke's window took 2 to 4 s to appear at each start while the antivirus checked it. From the
window appearing to the full list: Arke 0.3 s, File Pilot 2.7 s, File Explorer 5.3 s.<br>
‡ A Windows share on a laptop over Wi-Fi (about 20 MB/s). Arke copies several files at once and asks
for SMB compression, which helps text most; already compressed files gain less.<br>
[How this was measured](docs/benchmarks.md)

## Install

Both downloads are the same Arke, with the same features and updates:

- **Installer**: adds Arke to the Start menu and to Settings › Apps, for your account without
  administrator approval, or for all users.
- **Portable**: a single exe that runs from any folder. Settings › About and updates › **Remove Arke
  from this PC** removes it.

With [Scoop](https://scoop.sh), which then keeps it up to date:

```bash
scoop bucket add arke https://github.com/Koimsurai/scoop-bucket
scoop install arke/arke
```

Arke checks GitHub for a new version about once an hour and installs only files signed with its own
key. The exes aren't code-signed for Windows, so SmartScreen may ask for confirmation the first time.

### Linux preview

Arke runs on Linux too, as a preview that comes with the release candidates for now: X11 and Wayland,
x86_64 and ARM64. This installs it in your home folder, without root:

```bash
curl -fsSL https://github.com/Koimsurai/Arke/releases/latest/download/install.sh | sh
```

[Packages, distributions and what works so far](https://github.com/Koimsurai/Arke/issues/65)

## FAQ

<details>
<summary><b>Does AGPL affect me if I just use it, at home or at work?</b></summary>

No. The license only adds obligations when you distribute a modified Arke (or offer it over a
network); using it, including inside a company, carries none.

</details>

<details>
<summary><b>What does it change on my system, and how do I remove it?</b></summary>

Nothing unless you ask. The installer, the optional search service and the optional "Open folders in
Arke" setting write to the registry, and each is undone when you remove it or turn it off.
[What Arke changes on your system](docs/system-changes.md) lists every key and file. Settings › About
and updates › **Remove Arke from this PC** removes it all.

</details>

<details>
<summary><b>Why does SmartScreen or my antivirus warn about it?</b></summary>

The exes aren't code-signed, and a new unsigned exe has no reputation with SmartScreen. Each release
comes with SHA-256 checksums and a VirusTotal scan, `gh attestation verify arke-<version>.exe -R
Koimsurai/Arke` confirms that an exe was built by this repository's release workflow, and you can
build it from source yourself.

Some antivirus software blocks each new version until you allow it. If it stops the new version after
an update, Arke puts the version you had back and says so; allow `arke.exe` and update again.

</details>

<details>
<summary><b>Will there be a Linux or macOS version?</b></summary>

Linux is in [preview](#linux-preview). macOS comes later: a first round of research shows Arke can run
there, but there is no date yet ([where it stands](https://github.com/Koimsurai/Arke/discussions/1314)).

</details>

## What Arke won't do

These come up often and are settled; [the reasons and what to use instead](docs/what-arke-wont-do.md).

- **Plugins that run inside Arke.** Other programs work with it through the
  [integration API](docs/integration.md).
- **Put code into other programs by default.** Replacing their Open and Save dialogs would need it;
  [where that stands](https://github.com/Koimsurai/Arke/discussions/1288).
- **Run as administrator on its own.** Only the operation that needs it asks.
- **Special support for a single program.**
- **Windows' own context menu** in place of Arke's. Other programs' items are in Arke's menu too, all in
  the first level if you like.
- **Network access you didn't ask for**, or telemetry.
- **A web browser** inside Arke.
- **A setting for every preference**, or **anything that makes Arke slower**.
- **Pull requests**, until around 1.0.

## Feedback

**Settings › About and updates › Report a problem** fills in an issue with your versions, the main
settings and the latest log lines, with your account, computer, server and file names taken out. On
Windows it also says how Arke is installed (folder names hidden) and its memory use, the antivirus
products Windows Security lists and whether they are on, the antivirus file system filters, and each
drive's type, file system, Dev Drive, BitLocker lock and free space (labels hidden). You see the exact
text before anything is sent. If Arke won't start, the log is `%LOCALAPPDATA%\Arke\arke.log` (on
Linux, `~/.local/state/arke/arke.log`). Ideas and wording corrections are welcome as
[issues](https://github.com/Koimsurai/Arke/issues) too.

## Supporting Arke

Arke is free and open source, with no paid version, and every feature is for everyone. If you'd like to
say thanks, you can on [Ko-fi](https://ko-fi.com/koimsurai) or, with WeChat Pay or Alipay, on
[爱发电 (Afdian)](https://afdian.com/a/koimsurai).
The money goes only to the AI tools Arke is built with and to machines to test it on. It unlocks nothing,
and not supporting is completely fine.

## Building from source

You need Windows 10 or 11, the MSVC build tools and rustup.

```bash
cargo arke                     # run
cargo nextest run --workspace  # tests
```

[CONTRIBUTING.md](CONTRIBUTING.md) has the conventions and the release process,
[docs/architecture.md](docs/architecture.md) how the code is laid out.

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by
[SignPath Foundation](https://signpath.org/). Committers, reviewers and approvers:
[Koimsurai](https://github.com/Koimsurai). Only exes built by this repository's release workflow on
GitHub Actions from a tagged commit are signed, and each release is approved by hand before it is
signed.

## Privacy

Arke doesn't collect or send any data about you or your files. It goes online only to check GitHub for
a new version (can be turned off), to download one, and to reach the network locations you open
yourself ([details](docs/system-changes.md#network-access)).

## Acknowledgements

Arke is built on [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), the UI framework
of the Zed editor. The search syntax follows [Everything](https://www.voidtools.com/), the look owes a
lot to the [Files](https://files.community/) app, and the tab sidebar is a nod to the Arc browser.
Thanks to the [LINUX DO](https://linux.do) community.

Arke was the app pick of [Windows Weekly 1013](https://twit.tv/shows/windows-weekly/episodes/1013) and has
been covered by [Thurrott](https://www.thurrott.com/windows/windows-11/344630/tip-get-this-free-rust-based-file-explorer-replacement),
[Neowin](https://www.neowin.net/news/all-new-windows-11-file-explorer-shows-insane-speed-feats-vs-official-microsoft-app/),
[Wccftech](https://wccftech.com/this-free-rust-based-windows-11-file-explorer-alternative-sends-20000-files-to-the-recycle-bin-in-just-0-2-seconds-over-200x-faster-than-microsofts-own/),
[Mado no Mori](https://forest.watch.impress.co.jp/docs/review/2163895.html) (Japanese),
[WinFuture](https://winfuture.de/news,163197.html) (German),
[IT-Connect](https://www.it-connect.fr/arke-alternative-explorateur-fichiers-windows/) (French) and
[Ruan Yifeng's tech weekly #420](https://www.ruanyifeng.com/blog/2026/11/weekly-issue-420.html) (Chinese).
It is listed in [awesome-rust](https://github.com/rust-unofficial/awesome-rust),
[awesome-gpui](https://github.com/zed-industries/awesome-gpui) and on
[AlternativeTo](https://alternativeto.net/software/arke/about/).

## The name

Arke (AR-kee) is the twin sister of Iris, the Greek goddess of the rainbow and messenger of the gods.
I first wanted to call it Iris: fast, beautiful, and always carrying things from one place to another.
But everyone already knows Iris. Arke had shimmering wings too, until she sided with the Titans and
Zeus took them away. Some say she is the second, fainter rainbow beside her sister's, so look for her
next time you see a double one. The name is also a nod to the Arc browser.

## Star history

<a href="https://www.star-history.com/#Koimsurai/Arke&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=Koimsurai/Arke&type=Date&theme=dark">
    <img src="https://api.star-history.com/svg?repos=Koimsurai/Arke&type=Date" alt="Arke's GitHub stars over time">
  </picture>
</a>

## License

[AGPL-3.0](LICENSE). Third-party notices are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), the
dependencies' license texts in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

You can fork and change Arke. If you publish a modified version, keep the copyright notice, say that
it is modified, and give it its own name and logo: see [NOTICE](NOTICE) and
[TRADEMARK.md](TRADEMARK.md).

Copyright © 2026 Koimsurai ([NOTICE](NOTICE))
