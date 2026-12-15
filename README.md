<p align="center">
  <a href="https://github.com/LY134774/Lucent/releases/download/v3.1.7-ly.1/Lucent-317-Film.mp4"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/cover.jpg"><img src="docs/intro.webp" width="100%" alt="Lucent 定制版 · 桌面，留给你。点击观看 72 秒产品短片"></picture></a>
</p>

<h1 align="center">Lucent 定制版</h1>

<p align="center">把常用应用、音乐和日程放进 Windows 程序坞。<br>开启自动隐藏，鼠标移到底边，它就出现。</p>

<p align="center">
  <a href="https://github.com/LY134774/Lucent/releases/download/v3.1.7-ly.1/Lucent-Obsidian_3.1.7-LY.1_Windows-x64.exe"><img src="docs/download.svg" width="238" alt="下载 Windows x64 一键启动 EXE"></a>
</p>
<p align="center">
  <strong>3.1.7-LY.1</strong>　·　Windows 10 / 11　·　x64<br>
  <a href="https://github.com/LY134774/Lucent/releases/download/v3.1.7-ly.1/Lucent-317-Film.mp4">▶ 观看短片 · 1 分 12 秒</a> · <a href="https://github.com/LY134774/Lucent/releases/download/v3.1.7-ly.1/Lucent-Obsidian_3.1.7-LY.1_Windows-x64.zip">免安装 ZIP</a> · <a href="https://github.com/LY134774/Lucent/releases">更新记录</a>
</p>

## 桌面，留给你。

![时钟、日历、相框与待办](docs/desktop.jpg)

开启「双击隐藏桌面图标」，双击桌面空白处就能藏起所有图标。再双击一次，图标回到原位。

想把程序坞挪到顺手的位置？关闭「程序坞自动吸附」，拖动空白处。右键选择「添加小组件」，搜索「桌面小组件」，就能把时钟、日历、相框等 **8 种卡片**直接摆在桌面上。

## 让程序坞配合你的壁纸

![固定壁纸下调整玻璃磨砂与程序坞圆角](docs/glass.jpg)

在「设置 → Liquid Glass」里选一种配色，或换上玻璃表面。壁纸细节多，可以提高磨砂程度，让图标更清楚。圆角和程序坞高度也能单独调。

## AI 额度何时恢复？

![AI 剩余额度示意，5 小时额度已恢复，每周剩余 49%](docs/quota.jpg)

把 Codex 或 Claude 放到程序坞，随时查看还剩多少额度、多久重置。点击图标就能刷新，读取失败时点卡片重试。

在「设置 → 自动化 → AI 额度恢复提醒」选好产品。到了新周期，Lucent 读到可用额度恢复后才会提醒你。

## 选一种喜欢的点击声

![29 套交互音效，星轨主题试听示意](docs/sound.jpg)

内置 **29 套交互音效**。试试「空气」的轻柔滑音、「冰晶」的清脆共鸣，或「星轨」的五声音阶。打开设置，搜索「交互音效」，选中主题后点「试听主题」。喜欢安静，就把总音量调到 0。

## 常用操作

| 你想做的事 | 在 Lucent 里怎么做 |
| --- | --- |
| 看见微信等应用的提醒 | 开启「应用通知时闪动图标」。当 Windows 发出任务栏提醒时，对应图标会闪动。 |
| 按原来的方式启动应用 | 程序坞优先使用匹配的桌面快捷方式，保留启动参数和工作目录。有多个候选时沿用原启动方式。 |
| 一边工作，一边听歌 | 把播放器拖出程序坞。支持跳转的播放器可以拖动进度条，松手后切换进度。 |

<details>
<summary><strong>更多小组件与使用技巧</strong></summary>

- **桌面卡片**　天气、日历、时钟、播放器、相框、祈祷时间、待办和笔记。
- **效率工具**　搜索应用、最近文件、常用文件夹、剪贴板、番茄钟和日历订阅。
- **电脑状态**　CPU、GPU、内存、电量、网速和音量。点程序坞里的向上箭头查看隐藏的托盘图标。
- **AI 额度**　支持 ChatGPT / Codex、Claude、Gemini、GLM 和 Antigravity 等。不同服务提供的数据不同。Antigravity 需要已登录的 `agy` 1.5.22 或更高版本。
- **动态刘海**　在「设置 → 小组件」开启。把小组件拖到屏幕顶部中央即可放入，右键点击会关闭刘海。
- **开发与自动化**　GitHub 通知、自定义 API、会议提醒、订阅续费提醒等。联网组件需按服务配置账号、密钥或订阅地址。


</details>

## 启动与升级

1. 正在用旧版？先从程序坞菜单选择「还原任务栏并退出」。
2. [下载一键启动 EXE](https://github.com/LY134774/Lucent/releases/download/v3.1.7-ly.1/Lucent-Obsidian_3.1.7-LY.1_Windows-x64.exe) 并双击。使用 ZIP 时请完整解压，再双击 `Start-LUCENT-3.1.cmd`。
3. 把鼠标移到屏幕底边唤出程序坞。想临时恢复 Windows 任务栏，按 **Ctrl + Alt + Shift + R**。

升级前建议备份 `%LOCALAPPDATA%\LucentObsidianLYTest`。两种启动方式共用该目录。从 2.1.6 升级时，旧配置独立保留，布局不会自动迁移。

<details>
<summary><strong>源码、编译与校验</strong></summary>

[查看 3.1.7 源码](https://github.com/LY134774/Lucent/tree/codex/obsidian-3.1.7-ly.1) · [下载源码包](https://github.com/LY134774/Lucent/releases/download/v3.1.7-ly.1/Lucent-Obsidian_3.1.7-LY.1_Source.zip) · [核对 SHA-256](https://github.com/LY134774/Lucent/releases/tag/v3.1.7-ly.1)

构建定制版时，请按源码包内的 `BUILD-zh-CN.md` 准备 SND 素材。预编译的 EXE 和免安装 ZIP 已包含全部音效。主分支保留 2.1.6 代码。

</details>

## 开源与致谢

感谢 [Ayoub-Yone](https://github.com/Ayoub-Yone) 开发 [Lucent](https://github.com/Ayoub-Yone/Lucent) 和 [Lucent Obsidian](https://github.com/Ayoub-Yone/Lucent-Obsidian)。本定制版基于 [Obsidian 3.0.17](https://github.com/Ayoub-Yone/Lucent-Obsidian/releases/tag/v3.0.17)。片中界面根据定制版重绘，使用示例数据。短片配乐《Orbit》和操作音效为独立创作。

软件自身的音效包括原创主题、[SND](https://snd.dev/) 和 [UI SFX](https://github.com/romainsimon/uisfx)。请参阅发行包中的 `LICENSE`、`CREDITS.md` 和 `Sound-Sources.md`。

[历史版本](https://github.com/LY134774/Lucent/releases) · [反馈问题](https://github.com/LY134774/Lucent/issues) · [MIT 许可](https://github.com/LY134774/Lucent/blob/main/LICENSE)
