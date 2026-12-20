# Keepraw Music 开发文档

- [贡献指南](../CONTRIBUTING.md)：代码风格、开发与检查命令。
- [发行流程](RELEASING.md)：本地构建、发行包和对应源码。
- [无障碍说明](../ACCESSIBILITY.md)。

前端通过 `src/lib/tauri/` 中的类型化包装调用 Rust 命令。播放进度独立于全局播放状态，避免进度通知重渲染主界面。扫描、解码、标签和歌单逻辑位于 `src-tauri/crates/core`；桌面窗口、文件监听、系统媒体控制和 IPC 由 `src-tauri/crates/app` 管理。应用使用 SQLite，每个档案有独立的数据库。
