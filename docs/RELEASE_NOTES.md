# Lunivra 1.0.0-beta.2

让机箱灯光，融入日常。Beta 2 把登录自启做进设置页，并统一本地部署的 Lunivra 名称。已有场景、颜色输出和设备校正保持原样。

## 下载与开始

1. 下载 `Lunivra-1.0.0-beta.2-windows-x64.zip` 并解压到固定目录，保留随附许可文件。
2. 单独运行 OpenRGB，启用支持 **SDK v6** 的本机服务：`127.0.0.1:6742`。
3. 运行 `Lunivra.exe`，选择一个场景。关闭窗口后程序留在托盘；退出请使用托盘菜单。

Windows x64 和 WebView2 Runtime 为运行条件。便携包未签名，无需安装；不包含 OpenRGB、设备驱动或 Runtime。界面目前为简体中文。

`SHA256SUMS.txt` 提供下载文件的校验值。源码另提供 `Lunivra-1.0.0-beta.2-source.zip`；程序包中的 `release.json` 记录构建版本与源码提交，内附逐文件校验清单。

## 这一版

- **登录自启。** 设置 →“登录时启动”，登录后静默进入托盘；与主屏保存的开机默认灯效分开管理，新用户默认关闭。离线也能设置，无需管理员权限。
- **真实系统状态。** 打开设置和返回窗口时读取 Windows 当前状态；识别程序位置变化、旧版启动项与系统禁用。保存失败可重试，被 Windows 禁用时提供系统管理入口，不绕过禁用决定，不增加后台轮询。
- **统一部署。** 本地部署脚本使用 `Lunivra\Lunivra.exe` 和 Lunivra 开始菜单快捷方式，保留旧版备份、自启选择及原有数据。已下载的便携版需手动更新程序，仓库发布不会自动替换本机旧版本。
- **场景与微调。** 精选氛围场景、自定义场景、整机与设备分组控制、接口命名和闪灯定位。
- **统一外观。** 浅色、深色与跟随系统，玻璃控件和可关闭的动态机箱预览。
- **随屏联动。** Windows 熄屏时保存并关灯，亮屏后恢复，支持暂停与撤销。
- **颜色输出。** 目标 sRGB 与设备输出分开管理；场景和手动选色共用转换，各设备可分别配置响应参数。
- **安静常驻。** 关闭窗口销毁 WebView 界面，托盘继续工作；后台不持续轮询设备。

## 当前支持范围

实测为 Windows 11、技嘉 Z890 GAMING X WIFI7 的灯光接口与两条 ENE DRAM。其他硬件取决于 OpenRGB 驱动和设备能力，欢迎提供兼容性反馈。界面中的机箱与转动是预览，不读取实际风扇 RPM。

本机目视配色已按当前效果收敛，校色文件不随包分发，也不作为其他设备的默认值。显示器与灯具并不天然同色；参考转换和设备参数不等同于色度计标定。设备自己生成的彩虹、波浪模式不承诺逐色校正。

## 验证与反馈

本地 35 项 Rust 回归通过，2 项专用硬件测试按默认设置跳过。新增注册表测试覆盖启用、关闭、移动路径、旧项迁移、Windows 禁用和无关启动项保留。另有 9 项本机原生窗口检查，以及 8 项界面状态检查，覆盖真实开关读写、重新开窗、键盘操作、SDK 离线、失败恢复、系统状态刷新和窄窗口；浅色与深色设置已检查。原有配置、校色和灯效快照按文件哈希确认不变。

此前另做了 12 组真实 SDK 颜色链路检查；本次不调整颜色。窗口循环、交互压力和 10 分钟性能记录另见仓库文档，不能当作本版全天或全硬件验证。未实际重启 Windows，系统登录时序仍需真实登录验证。

遇到问题请在 Issues 中选择缺陷或硬件反馈模板，提供复现步骤、Windows/OpenRGB 版本与设备型号。公开日志前移除序列号、个人路径和敏感信息。

---

## English

**A calmer way to light your PC.** Beta 2 adds an opt-in login-startup switch in Settings and consistent local deployment naming. Existing scenes, colour output and device calibration are unchanged.

Download the Windows ZIP, extract it, then run `Lunivra.exe`. Keep its bundled notices. OpenRGB SDK v6 on `127.0.0.1:6742` and WebView2 Runtime are required separately. This is an unsigned portable build; the UI is currently in Simplified Chinese.

Use **登录时启动** in Settings to launch silently in the tray at Windows sign-in. Keep the executable in a fixed directory. The switch reads the system's state independently of the lighting server, recognizes moved and system-disabled entries, and provides retry or Windows Startup Apps actions. It does not override Windows disabling, enable startup for fresh users, or add background polling. The main-screen bookmark saves startup lighting separately. Existing portable builds require a manual update; publishing a release does not replace local files automatically.

Thirty-five Rust regression tests pass, with two dedicated hardware tests skipped by default. Nine native-window checks and eight UI-state checks cover real startup writes, fresh-window persistence, keyboard access, offline SDK operation, recovery and narrow layouts. Existing preference, calibration and snapshot files retain their hashes. Login startup has isolated registry coverage; a real Windows restart has not been performed. Previously recorded performance and hardware results retain their original scope.

The tested setup is Windows 11, Gigabyte Z890 GAMING X WIFI7 lighting interfaces and two ENE DRAM controllers. Other hardware remains unverified. Machine-specific colour profiles are not bundled or treated as universal defaults. The case animation is illustrative, not fan telemetry.

Source and SHA-256 checksums accompany the release. The binary package includes dependency notices, a per-file checksum list and source-commit metadata. Report reproducible issues through the repository templates, with private details removed.
