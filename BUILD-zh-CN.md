# 构建 Lucent 3.1.7 定制版

基于 [Lucent Obsidian 3.0.17](https://github.com/Ayoub-Yone/Lucent-Obsidian/tree/bc8000d6662a29871ed148fd8f9faee7d16d8db4)。请使用发布附件 Lucent-Obsidian_3.1.7-LY.1_Source.zip。

## 准备声音

应用内已含全部交互音效。以下步骤只适用于从源码编译。请先阅读 [SND 素材使用条款](https://snd.dev/)，从官网下载以下三个原始 ZIP，保持原名，放到同一个文件夹。

- [SND01_sine.zip](https://snd.dev/assets/sounds/SND01_sine.zip)
- [SND02_piano.zip](https://snd.dev/assets/sounds/SND02_piano.zip)
- [SND03_industrial.zip](https://snd.dev/assets/sounds/SND03_industrial.zip)

在源码根目录运行以下命令，将示例路径换成上面的文件夹。脚本只用 Python 3 标准库，离线核对三个 ZIP 的 SHA-256，再补齐 42 段音效。若已有文件与预期不同，脚本会停止。详细来源见 crates/lucent-core/assets/interaction-sounds/SOURCES.md。

```powershell
python .\prepare-snd.py "D:\SND"
```

## 编译

使用 Windows x64、Rust stable MSVC、Microsoft C++ Build Tools 和 Windows SDK。在源码根目录用 PowerShell 执行以下命令。

```powershell
$env:LUCENT_ISOLATED_TEST_BUILD = '1'
cargo build --locked --release --target x86_64-pc-windows-msvc -p lucent-app --target-dir target
```

将 target\x86_64-pc-windows-msvc\release\lucent-obsidian.exe 放在 Start-LUCENT-3.1.cmd 同一目录，退出正在运行的 Lucent，再用该脚本启动。该版本和 GitHub 3.0 和 3.1.0 定制版共用配置目录。
