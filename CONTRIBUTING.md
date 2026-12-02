# Contributing / 参与贡献

欢迎通过 issue 讨论设备兼容、交互或缺陷，再提交针对性修改。请勿在 issue 或截图中公开设备序列号、用户路径、密钥或完整日志。

## 开发

准备 Windows、Rust 和 Tauri 的构建依赖，参见 [README](README.md)。前端位于 `dist/`，Rust/Tauri 代码位于 `src-tauri/src/`。

```powershell
cargo build --locked --features tauri/custom-protocol --manifest-path .\src-tauri\Cargo.toml
cargo test --locked --features tauri/custom-protocol --manifest-path .\src-tauri\Cargo.toml
```

普通测试的应用数据使用独立临时目录。标记为 `ignored` 的硬件测试默认不会运行；它们依赖本机服务，其中部分会实际改变灯光。只有在理解测试内容并准备独立配置目录及可恢复的硬件环境后才手动运行。

提交前请说明问题、行为变化、设备与软件版本，以及已经完成的验证。没有相关硬件时，请明确说明，不把模拟结果写成实机结果。保留第三方代码和素材的许可信息。
