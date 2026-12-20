# 发布 Keepraw Music

1. 核对 npm、Cargo 和 Tauri 配置中的发行版本，运行仓库检查。
2. Windows 本地运行 `bun run tauri build --bundles nsis,msi`，验证安装、启动和卸载。产物位于 `src-tauri/target/release/bundle/`。
3. GitHub Actions 在 `v*` 标签上构建 Windows、Linux、macOS 的发行包。发布的二进制和该标签的对应源码归档上传到同一个 GitHub Release，并保留 LICENSE、NOTICE 与第三方声明。
4. 来源和安装说明请参考 [README](../README.md)。发行包不启用应用内更新器。
