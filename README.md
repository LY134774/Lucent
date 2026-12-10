# Lucent 定制版

给 Windows 10 / 11（x64）用的浮动程序坞。把常用应用、音乐控制、日历、系统状态和 AI 额度放在桌面边缘，外观和布局可以自己调。

**[下载 Windows x64 安装包](https://github.com/LY134774/Lucent/releases/download/v2.1.6-ly.1/Lucent_2.1.6-LY.1_x64-setup.exe)** · [版本说明](https://github.com/LY134774/Lucent/releases/tag/v2.1.6-ly.1) · [原项目](https://github.com/Ayoub-Yone/Lucent)

## 视频演示

[![Lucent 视频封面，点击下载观看](docs/lucent-demo-cover.jpg)](https://github.com/LY134774/Lucent/releases/download/v2.1.6-ly.1/Lucent-Demo.mp4)

[下载完整演示视频（MP4，约 29 秒）](https://github.com/LY134774/Lucent/releases/download/v2.1.6-ly.1/Lucent-Demo.mp4)。视频展示 Lucent 的基础界面和使用方式，下面是这一版的定制功能。

## 2.1.6-LY.1 有什么

| 我想做什么 | 怎么用 |
| --- | --- |
| 看到微信等应用的消息提醒 | 打开「应用通知时闪动图标」。应用在 Windows 请求任务栏提醒时，程序坞图标会原地一闪一现，点开应用后停闪。 |
| 一键收起桌面图标 | 打开「双击隐藏桌面图标」。双击桌面空白处隐藏，再双击恢复。 |
| 把程序坞停在自己喜欢的位置 | 关闭「程序坞自动吸附」，拖动程序坞空白处或图标间隙。 |
| 临时调出 Windows 原生任务栏 | 按 **Ctrl + Alt + Shift + R** 显示，再按一次回到原来的隐藏状态。 |

### 这一版同步了官方 2.1.6

- 托盘图标可以实时更新。点程序坞的 `^`，右键一个图标并选「固定在栏上」，就能把它放在箭头旁边。
- 修复把独立播放器拖到屏幕上半部分后，播放器可能消失的问题。
- 改善 Discord、Slack 等应用升级后，程序坞里可能出现重复图标的问题。

[查看官方 2.1.6 更新记录](https://github.com/Ayoub-Yone/Lucent/releases/tag/v2.1.6)

## 桌面和小组件

![Lucent 程序坞在桌面底部的显示效果](docs/lucent-dock.png)

![搜索、音乐、日历、AI 额度、系统状态和音量等小组件](docs/lucent-widgets.png)

## 安装和升级

1. 下载 [Windows x64 安装包](https://github.com/LY134774/Lucent/releases/download/v2.1.6-ly.1/Lucent_2.1.6-LY.1_x64-setup.exe)。
2. 如果 Lucent 已在运行，先从菜单退出，再运行安装包。
3. 更新后会继续读取 `%APPDATA%\lucent` 中的设置。固定项目、小组件布局和外观会从原设置载入。
4. 在 Lucent「设置 → 程序坞和任务栏」里，可以管理任务栏显示、图标闪动、桌面双击和自动吸附。

安装包的 SHA-256 校验值见[版本说明](https://github.com/LY134774/Lucent/releases/tag/v2.1.6-ly.1)。

## 从源码编译

需要 Windows 10 / 11（x64）、Node.js 20+、Rust MSVC 工具链和 WebView2。

```powershell
npm ci
npm run build
cargo build --release --locked --manifest-path src-tauri/Cargo.toml
```

## 开源许可

此分支基于 [Ayoub-Yone/Lucent](https://github.com/Ayoub-Yone/Lucent)，采用 [MIT 许可证](LICENSE)。原项目的资源和鸣谢见 [CREDITS.md](CREDITS.md)。定制版问题可提交到[本仓库 Issues](https://github.com/LY134774/Lucent/issues)。
