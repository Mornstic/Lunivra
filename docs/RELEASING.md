# 发布准备

当前版本：**1.0.0-beta.10，Windows x64 便携 Beta**。公开入口为 [Mornstic/Lunivra](https://github.com/Mornstic/Lunivra)，下载与变更见[发行页面](https://github.com/Mornstic/Lunivra/releases/tag/v1.0.0-beta.10)。构建状态以 [Windows CI](https://github.com/Mornstic/Lunivra/actions/workflows/windows.yml) 的实际记录为准。

## 发布约定

- 颜色按本机目视可用效果收敛，不在发布收尾中扩大视觉、功能或调色范围。后续根据真实使用与兼容性反馈改进。
- 对公开源码的精确提交运行 Windows CI；发行二进制取自该成功任务的 artifact，不以另一个本地构建冒充线上构建。
- Beta 标记为 prerelease。便携包、源码包与 SHA-256 清单对应同一源码提交，`release.json` 记录来源。
- 本机校色文件保留在应用数据目录，不随包分发，也不作为其他设备的默认参数。旧私人历史与诊断资料不进入公开仓库。
- 已有性能和实机证据按实际版本与范围引用，不把历史验证描述成本轮重新执行。
- 线上 CI、下载资源、标签提交与校验值在发布后重新核对；仅完成本地构建不能视作发布完成。

## 本地验证与打包

```powershell
node --check dist/app.js
node --check dist/glass-optics.js
python tools/check_release.py
cargo test --locked --features tauri/custom-protocol --manifest-path src-tauri/Cargo.toml
cargo build --locked --release --features tauri/custom-protocol --manifest-path src-tauri/Cargo.toml
python tools/prepare_binary.py --output-dir tmp/release-review/portable
python tools/prepare_source.py --output tmp/release-review/lunivra-source.zip
```

打包要求新的输出位置，不覆盖旧候选。便携包准备工具可加 `--offline` 使用本机依赖缓存。它不编译程序，应先构建对应版本；`release.json`、程序文件版本与根配置应一致。

源码包排除 `.git`、`tmp`、`target`、本地参考资料、设计迭代图和用户应用数据。便携包包含运行程序、使用说明、颜色配置说明、发行说明、资源和依赖许可、版本信息与逐文件校验清单。两者均不捆绑 OpenRGB、驱动、WebView2 Runtime 或个人校色文件。

## 产品与验证边界

当前实测 Windows 11、技嘉 Z890 GAMING X WIFI7 的灯光接口与两条 ENE DRAM。其他设备兼容性没有系统建立。界面机箱是示意，不读取风扇 RPM；设备自主生成的彩虹模式不承诺逐色校正。

本机目视校正收敛不等于色度计标定，也不要求为首发继续追逐照片的轻微差别。已有 10 分钟动态性能、窗口循环和近期真实 SDK 检查不等于全天稳定性或全硬件验证。具体证据范围见[性能记录](PERFORMANCE.md)与[颜色输出](COLOR.md)。

便携包未签名，不是安装器。项目 MIT 不覆盖分别授权的依赖；分发保留随附通知和对应源代码获取说明。自动路径与凭据扫描不能代替对实际发布清单的审阅。
