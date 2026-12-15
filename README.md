# Lucent 3.1.7 定制版

**给 Windows 桌面加一条可以自己摆放的程序坞。** 固定常用应用、看微信提醒、控制音乐、查日程和 AI 额度，都可以从这一条栏完成。适用于 Windows 10 / 11（x64）。

**[下载 3.1.7 一键启动 EXE（Windows x64）](https://github.com/LY134774/Lucent/releases/download/v3.1.7-ly.1/Lucent-Obsidian_3.1.7-LY.1_Windows-x64.exe)** · [免安装 ZIP](https://github.com/LY134774/Lucent/releases/download/v3.1.7-ly.1/Lucent-Obsidian_3.1.7-LY.1_Windows-x64.zip) · [更新说明与 SHA-256](https://github.com/LY134774/Lucent/releases/tag/v3.1.7-ly.1) · [3.1.7 源码](https://github.com/LY134774/Lucent/releases/download/v3.1.7-ly.1/Lucent-Obsidian_3.1.7-LY.1_Source.zip)

## 3.1.7 桌面小组件与日历修复

- 右键程序坞，选择「添加小组件」，搜索「桌面小组件」。添加后可在桌面显示日历、时钟、相框等 8 种卡片。
- 修复添加和恢复桌面日历时可能发生的闪退。卡片会按实际尺寸寻找空位，拖动松手后调整越界位置。空间不足时仍可能部分重叠。
- 新增动态刘海、经典模式、音乐进度拖动及 AI 账号登录入口。Antigravity 额度显示需要已登录的 agy 1.5.22 或以上版本。

## 3.1.6 主题切换和右键菜单修复

- 切换主题后重新计算程序坞位置。第一次打开右键菜单时自动留出足够空间，开始按钮的形状选项支持中文。
- 可锁定小组件和程序坞尺寸，调整最小化图标透明度。AI 剩余额度为 0% 时，空进度条也会显示红色。

## 3.1.5 查看剩余额度与手动刷新

- ChatGPT / Codex、Claude、Gemini 和 GLM 的周期额度显示剩余百分比。点击 AI 图标可刷新，未获取到数据时点击卡片重试。详情保留用量预测。
- 在「设置 → 自动化 → AI 额度恢复提醒」选择产品和提示音。程序检测到新周期且用量下降后才提醒，缺失用量时跳过。
- 新用户默认使用 Windows 的 Alt+Tab，已有设置不变。改进双击桌面空白处隐藏和恢复图标的识别。

## 3.1.2 修复应用启动问题

从程序坞打开应用时，Lucent 会优先使用能明确匹配的桌面快捷方式，保留启动参数和工作目录。找不到匹配项或有多个候选时，沿用原启动方式。

EXE 和免安装 ZIP 现在只单独保存 Lucent 的配置，其他应用继续使用 Windows 原来的用户目录，避免出现书签或设置看起来丢失的情况。若应用仍在后台运行，请保存工作并从应用菜单完整退出，再从程序坞打开。

## 3.1 新增交互音效

在设置中搜索「交互音效」，点击「音效主题」即可切换整套声音。点击「试听主题」，依次听到点击、滚动和扫过图标的声音。

- **29 套主题**，包括 SND 正弦、钢琴、工业，以及空气、液态、触感、冰晶和星轨等原创主题。默认选用 SND 正弦，所有音效共用一个总音量，默认 40%，调到 0 即可静音。
- 鼠标扫过不同图标时有声音，滚轮只有在图标实际移动时才发声。打开或关闭开始菜单和托盘、最小化或恢复窗口也有对应反馈。
- 其中 11 套主题为滚动和扫过分别准备了 5 段声音，连续操作时轮换播放。

## 视频演示

https://github.com/user-attachments/assets/83c999a9-c33a-48e1-8132-5b23c3734523

[下载原始 MP4（约 29 秒）](https://github.com/LY134774/Lucent/releases/download/v2.1.6-ly.1/Lucent-Demo.mp4) · 这段视频来自 2.1.6 发布页，展示基础操作。3.1 的交互音效可在应用内试听。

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

## 启动和升级

1. 如果旧版正在运行，请先从程序坞菜单选择「还原任务栏并退出」。
2. 下载并双击 [Windows x64 一键启动 EXE](https://github.com/LY134774/Lucent/releases/download/v3.1.7-ly.1/Lucent-Obsidian_3.1.7-LY.1_Windows-x64.exe)。如果使用 [免安装 ZIP](https://github.com/LY134774/Lucent/releases/download/v3.1.7-ly.1/Lucent-Obsidian_3.1.7-LY.1_Windows-x64.zip)，请完整解压，再双击 `Start-LUCENT-3.1.cmd`。
3. 两种启动方式沿用 GitHub 3.0 和 3.1.0 定制版的配置目录 `%LOCALAPPDATA%\LucentObsidianLYTest`。从 2.1.6 切换到 3.1 时，原有配置独立保留，布局不会自动迁移。

## 版本记录

当前正式版为 **3.1.7-LY.1**，基于 Lucent Obsidian 3.0.17。

[3.1.7 更新说明与文件校验值](https://github.com/LY134774/Lucent/releases/tag/v3.1.7-ly.1) · [3.1.6 定制版](https://github.com/LY134774/Lucent/releases/tag/v3.1.6-ly.1) · [3.1.5 定制版](https://github.com/LY134774/Lucent/releases/tag/v3.1.5-ly.1) · [3.1.2 定制版](https://github.com/LY134774/Lucent/releases/tag/v3.1.2-ly.1) · [3.1.0 定制版](https://github.com/LY134774/Lucent/releases/tag/v3.1.0-ly.1) · [3.0 定制测试版](https://github.com/LY134774/Lucent/releases/tag/v3.0.0-ly.1) · [2.1.6 定制版](https://github.com/LY134774/Lucent/releases/tag/v2.1.6-ly.1)

## 从源码编译

**构建 3.1.7 请下载 [3.1.7 专用源码包](https://github.com/LY134774/Lucent/releases/download/v3.1.7-ly.1/Lucent-Obsidian_3.1.7-LY.1_Source.zip)**，解压后按 `BUILD-zh-CN.md` 准备 SND 素材并编译。预编译的 EXE 和 ZIP 已包含全部音效，使用时无需额外下载素材。

[3.1.7 定制源码](https://github.com/LY134774/Lucent/tree/codex/obsidian-3.1.7-ly.1) 与本次发布标签一致。仓库主分支保留 2.1.6 代码。

<details>
<summary>编译主分支的 2.1.6 版本</summary>

需要 Windows 10 / 11（x64）、Node.js 20+、Rust MSVC 工具链和 WebView2。

```powershell
npm ci
npm run build
cargo build --release --locked --manifest-path src-tauri/Cargo.toml
```

</details>

## 开源许可与致谢

3.1.7 基于 [Lucent Obsidian 3.0.17](https://github.com/Ayoub-Yone/Lucent-Obsidian/releases/tag/v3.0.17) 定制。音效来源包括 [SND](https://snd.dev/) 和 [UI SFX](https://github.com/romainsimon/uisfx)。代码许可和音效使用条款分别见下载包内的 `LICENSE`、`CREDITS.md` 和 `Sound-Sources.md`。

主分支基于 [Ayoub-Yone/Lucent](https://github.com/Ayoub-Yone/Lucent)，采用 [MIT 许可证](LICENSE)。原项目资源与鸣谢见 [CREDITS.md](CREDITS.md)。遇到问题可提交到[本仓库 Issues](https://github.com/LY134774/Lucent/issues)。
