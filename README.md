# Lucent 定制版

**给 Windows 桌面加一条可以自己摆放的程序坞。** 固定常用应用、看微信提醒、控制音乐、查日程和 AI 额度，都可以从这一条栏完成。适用于 Windows 10 / 11（x64）。

**[下载 Windows x64 安装包](https://github.com/LY134774/Lucent/releases/download/v2.1.6-ly.1/Lucent_2.1.6-LY.1_x64-setup.exe)** · [版本记录](https://github.com/LY134774/Lucent/releases/tag/v2.1.6-ly.1) · [原项目](https://github.com/Ayoub-Yone/Lucent)

## 视频演示

https://github.com/user-attachments/assets/83c999a9-c33a-48e1-8132-5b23c3734523

[下载原始 MP4（约 29 秒）](https://github.com/LY134774/Lucent/releases/download/v2.1.6-ly.1/Lucent-Demo.mp4) · 视频展示程序坞的基础界面和操作。

## 日常怎么用

![Lucent 程序坞在 Windows 桌面上的效果](docs/lucent-dock.png)

### 打开和切换应用

固定常用应用，查看哪些窗口正在运行，也可以从程序坞的搜索框启动已安装的应用或打开网址。按 **Windows 键**可打开 Lucent 的开始菜单。

### 看消息和后台应用

开启「应用通知时闪动图标」后，微信等应用在 Windows 请求任务栏提醒时，图标会在程序坞里原地闪动，点开应用后停闪。点 `^` 可以查看后台托盘图标，右键选「固定在栏上」就能把常用图标留在箭头旁边，也可以从图标菜单打开或退出支持的后台应用。

### 美化和整理桌面

调节玻璃效果、颜色、透明度、圆角和程序坞高度和窗口动画，也能用图片或 GIF 替换开始按钮。程序坞可以停靠在屏幕边缘，或关闭「程序坞自动吸附」后从空白处自由拖动。开启「双击隐藏桌面图标」后，双击桌面空白处即可隐藏或恢复图标。

### 决定任务栏什么时候显示

Lucent 可以和原生任务栏一起显示，也可以隐藏原生任务栏。想临时调回 Windows 任务栏，按 **Ctrl + Alt + Shift + R**，再按一次返回原来的隐藏状态。程序坞还支持贴边自动隐藏和「仅在桌面显示」。希望它出现在截图或直播里时，可以打开「在截图中可见」。

### 听歌、开会和日常办公

播放音乐时，可以在程序坞看歌名和封面、暂停或切歌，也能把播放器拖出来单独放置。日历支持通过 ICS 订阅看下一场会议和倒计时。待办、便笺、剪贴板历史、番茄钟和屏幕使用时间可以按需添加。

## 小组件一览

![Lucent 的应用搜索、媒体控制、AI 额度和系统小组件](docs/lucent-widgets.png)

| 想看什么 | 可以添加的小组件 |
| --- | --- |
| 应用和文件 | 应用搜索、固定和运行中的应用、隐藏托盘、常用文件夹、最近文件、虚拟桌面 |
| 时间和效率 | 时钟、世界时钟、天气、秒表、日历和日程时间轴、待办、便笺、剪贴板、番茄钟、屏幕使用时间 |
| 音乐和桌面装饰 | 播放控制、专辑封面、图片和 GIF 相框 |
| 电脑状态和快捷控制 | CPU、GPU、内存、网速、电量、系统盘空间、CPU 温度和占用排行。也能查看音量、亮度、输入语言和麦克风，并使用 Wi-Fi、蓝牙、热点、专注模式等快捷入口，以及安全弹出 U 盘 |
| AI 额度 | ChatGPT / Codex、Claude、Gemini、GLM 等额度或重置时间，以及 DeepSeek、Grok 等余额或预算信息。支持按用量阈值提醒 |

<details>
<summary>更多小组件和进阶功能</summary>

- **开发工具**包括GitHub 贡献和通知、LeetCode 刷题记录、自定义 API 计数器。
- **邮件和社交**包括Gmail 未读数，YouTube 订阅者，以及 X、Instagram、TikTok 关注数。
- **业务数据**包括Stripe、Polar、Dodo Payments、DataFast。
- **桌面工具**包括文件暂存架、日出日落与祈祷时间。
- **自动化和配置**支持会议前提醒、AI 额度预警、收入里程碑和订阅续费提醒。还能用布局配方快速切换、导入或导出整套外观和小组件。

需要联网的组件按类型配置账号、API 密钥或日历订阅地址。

</details>

## 安装和使用

1. 下载 [Windows x64 安装包](https://github.com/LY134774/Lucent/releases/download/v2.1.6-ly.1/Lucent_2.1.6-LY.1_x64-setup.exe)。升级前请先从菜单退出正在运行的 Lucent。
2. 安装后打开 Lucent，在「设置 → 程序坞和任务栏」里选择任务栏、图标闪动、桌面双击和吸附方式。
3. 在设置的「小组件」里挑选需要的内容。升级会继续读取 `%APPDATA%\lucent` 中的设置和布局。

## 版本记录

当前发行版为 **2.1.6-LY.1**。这版同步了官方 2.1.6 的托盘实时更新、固定托盘图标和独立播放器修复，同时保留定制版的消息闪动、桌面双击、自由拖动和任务栏快捷键。

[定制版更新说明和 SHA-256](https://github.com/LY134774/Lucent/releases/tag/v2.1.6-ly.1) · [官方 2.1.6 更新记录](https://github.com/Ayoub-Yone/Lucent/releases/tag/v2.1.6)

## 从源码编译

需要 Windows 10 / 11（x64）、Node.js 20+、Rust MSVC 工具链和 WebView2。

```powershell
npm ci
npm run build
cargo build --release --locked --manifest-path src-tauri/Cargo.toml
```

## 开源许可

此分支基于 [Ayoub-Yone/Lucent](https://github.com/Ayoub-Yone/Lucent)，采用 [MIT 许可证](LICENSE)。原项目资源与鸣谢见 [CREDITS.md](CREDITS.md)，定制版问题可提交到[本仓库 Issues](https://github.com/LY134774/Lucent/issues)。
