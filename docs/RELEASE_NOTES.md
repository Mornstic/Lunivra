# Lunivra 1.0.0-beta.1

让机箱灯光，融入日常。首个 Windows x64 Beta 提供一键场景、按设备微调，以及随屏关灯与恢复。

## 下载与开始

1. 下载 `Lunivra-1.0.0-beta.1-windows-x64.zip` 并解压，保留随附许可文件。
2. 单独运行 OpenRGB，启用支持 **SDK v6** 的本机服务：`127.0.0.1:6742`。
3. 运行 `Lunivra.exe`，选择一个场景。关闭窗口后程序留在托盘；退出请使用托盘菜单。

Windows x64 和 WebView2 Runtime 为运行条件。便携包未签名，无需安装；不包含 OpenRGB、设备驱动或 Runtime。界面目前为简体中文。

`SHA256SUMS.txt` 提供下载文件的校验值。源码另提供 `Lunivra-1.0.0-beta.1-source.zip`；程序包中的 `release.json` 记录构建版本与源码提交，内附逐文件校验清单。

## 这一版

- **场景与微调。** 精选氛围场景、自定义场景、整机与设备分组控制、接口命名和闪灯定位。
- **统一外观。** 浅色、深色与跟随系统，玻璃控件和可关闭的动态机箱预览。
- **随屏联动。** Windows 熄屏时保存并关灯，亮屏后恢复，支持暂停与撤销。
- **颜色输出。** 目标 sRGB 与设备输出分开管理；场景和手动选色共用转换，各设备可分别配置响应参数。
- **安静常驻。** 关闭窗口销毁 WebView 界面，托盘继续工作；后台不持续轮询设备。

## 当前支持范围

实测为 Windows 11、技嘉 Z890 GAMING X WIFI7 的灯光接口与两条 ENE DRAM。其他硬件取决于 OpenRGB 驱动和设备能力，欢迎提供兼容性反馈。界面中的机箱与转动是预览，不读取实际风扇 RPM。

本机目视配色已按当前效果收敛，校色文件不随包分发，也不作为其他设备的默认值。显示器与灯具并不天然同色；参考转换和设备参数不等同于色度计标定。设备自己生成的彩虹、波浪模式不承诺逐色校正。

## 验证与反馈

本地 30 项 Rust 回归通过，2 项专用硬件测试按默认设置跳过；另做了 12 组真实 SDK 颜色链路检查。解压便携包已验证启动、资源、设备读取、原有数据保留，以及关闭后的渲染进程释放。此前的窗口循环、交互压力和 10 分钟性能记录另见仓库文档，不能当作全天或全硬件验证。

遇到问题请在 Issues 中选择缺陷或硬件反馈模板，提供复现步骤、Windows/OpenRGB 版本与设备型号。公开日志前移除序列号、个人路径和敏感信息。

---

## English

**A calmer way to light your PC.** Lunivra's first Windows x64 Beta brings curated scenes, grouped lighting controls and display-linked off/restore through a separate OpenRGB SDK v6 server.

Download the Windows ZIP, extract it, then run `Lunivra.exe`. Keep its bundled notices. OpenRGB SDK v6 on `127.0.0.1:6742` and WebView2 Runtime are required separately. This is an unsigned portable build; the UI is currently in Simplified Chinese.

The tested setup is Windows 11, Gigabyte Z890 GAMING X WIFI7 lighting interfaces and two ENE DRAM controllers. Other hardware remains unverified. Machine-specific colour profiles are not bundled or treated as universal defaults. The case animation is illustrative, not fan telemetry.

Source and SHA-256 checksums accompany the release. The binary package includes dependency notices, a per-file checksum list and source-commit metadata. Report reproducible issues through the repository templates, with private details removed.
