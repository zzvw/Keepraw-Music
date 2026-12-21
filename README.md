# Keepraw Music

Keepraw Music 基于 [WaveFlow](https://github.com/InstaZDLL/WaveFlow)（© InstaZDLL，GPL-3.0-only）修改。修改版权：Copyright (C) 2026 Keepraw，同样以 GPL-3.0-only 许可。参见 [LICENSE](LICENSE)、[NOTICE](NOTICE) 和 [第三方声明](THIRD_PARTY_NOTICES.md)。

Keepraw Music 是面向 Windows 的离线桌面音乐播放器，使用系统 WebView2。不需要账号，不连接音乐服务，无遥测和广告。

## 功能

- 扫描并监听本地音乐目录，读取 ID3 等标签和内嵌封面；支持导入本地封面图片。
- 按专辑、艺人或流派浏览，搜索并筛选曲目；播放、暂停、上下首、进度、音量和队列控制。
- 创建和编辑本地歌单，读取内嵌歌词及同名 `.lrc` 等本地歌词文件；Windows 支持系统媒体按键（SMTC）。
- 提供简体中文和英语、Studio 与 Fluid 外观，以及 Windows 沉浸式标题栏。

## 下载与构建

从 [GitHub Releases](https://github.com/zzvw/Keepraw-Music/releases) 获取发行版。Windows x64 提供 `KeeprawMusic-<version>-x64.msi`，按当前用户安装到 `%LOCALAPPDATA%\Programs\Keepraw Music`，不要求管理员权限。可运行 `msiexec /i "KeeprawMusic-<version>-x64.msi" /qn` 静默安装。应用需要已安装的 WebView2 运行时；安装程序不联网下载它。分发二进制时，同一仓库的对应 Release 会同时提供该版本的完整对应源码归档。

需要 Bun、Rust 和 [Tauri 2 平台依赖](https://v2.tauri.app/start/prerequisites/)。Windows 需要 Microsoft C++ Build Tools、CMake 和 WebView2。

```sh
bun install --frozen-lockfile
bun run tauri dev
bun run tauri build # 只构建 MSI
```

Keepraw Music 使用 `com.keepraw.music` 下独立的应用数据目录。首次启动前请关闭 WaveFlow；如果 Keepraw Music 的数据目录为空或不存在，会从旧目录复制曲库、歌单、收藏、播放记录和设置，不会修改旧目录。缓存位置不会沿用，视频、插件等已移除的功能不会恢复。隐私说明见 [PRIVACY.md](PRIVACY.md)；问题和建议可到 [项目仓库](https://github.com/zzvw/Keepraw-Music) 反馈。
