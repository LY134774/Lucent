# Lucent 交互音效来源

- Sine 由 Yasuhiro Tsuchiya 设计，来自 [SND01 Sine](https://snd.dev/)，按该网站的素材使用条款用作 Lucent 内的交互反馈。点击、打开、关闭和切换分别选用 button、transition_up、transition_down、toggle_on。滚动使用 swipe_01 至 swipe_05，悬停使用 tap_01 至 tap_05。
- [SND 官方源包](https://snd.dev/assets/sounds/SND01_sine.zip)的 SHA-256 为 f662d9df0cf670b0d1a6f2d59d71494b7cc2f9631d100d60de1602ff72d937f2。
- [UI SFX 0.4.0](https://github.com/romainsimon/uisfx) 的素材采用 [CC0 1.0](https://github.com/romainsimon/uisfx/blob/main/LICENSE-AUDIO)。每套选用 press、snap、hover、open、close、toggle-on。
- UI SFX 官方 npm 源包的 SHA-256 为 fd2b482bc9addfe2f9f0223e97398bf4c6eaaf12714bb540cbd9c5c998b3050a。

SND 正弦主题保留原始 44100 Hz 单声道 16 位 WAV 和整段响度，只在播放时应用总音量。UI SFX 文件为 22050 Hz 单声道 16 位 PCM WAV，经过剪短、调整峰值及尾部淡出。

## 29 套主题版新增音效

- [SND02 Piano](https://snd.dev/assets/sounds/SND02_piano.zip) 由 Ayako Taniguchi 设计，SHA-256 为 8a265b23a61e5c46e6cfde8e905f3ce6adf0aabc8cec79fcd7237d900331a71e。
- [SND03 Industrial](https://snd.dev/assets/sounds/SND03_industrial.zip) 由 INDUSTRIAL JP 设计，SHA-256 为 3b4a342ac16d1dbdf1f73e4f9e5a119033cae98d31f2f55a8a8de8942461e7d3。
- 钢琴和工业使用与正弦相同的动作对应关系，保留 44100 Hz 原始音频采样。工业音效去掉了音频数据之后的 LIST 文件信息。
- 清透水滴使用 SND01 的 select、type 和 toggle。柔和琴键使用 SND02 的 type、select 和 toggle_off。精密按键使用 SND03 的 type、select、disabled 和 toggle_off。这三套为 Lucent 重新选配与混合，使用变速、滤波和渐弱，非 SND 官方套装。
- 以上 SND 素材按 [SND 使用条款](https://snd.dev/) 嵌入应用内，仅用于交互反馈。
- 空气、液态、触感、冰晶和星轨为 Lucent 原创合成音效，分别使用滤波噪声与柔和滑音、气泡升频、短促低频脉冲、非整数倍共鸣、调频与五声音阶。没有使用外部录音。

新增主题各有 14 个单声道 16 位 WAV，分别用于点击、滚动（5 段）、扫过（5 段）、打开、关闭和切换。试听依次播放点击、滚动、扫过的代表音。
