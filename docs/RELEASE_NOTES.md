# Lunivra 1.0.0-beta.6

**开机恢复交给系统，界面只在调灯时打开。**

## 开机之后，灯光自己恢复

设置中的“登录时启动”升级为 **开机恢复灯光**。启用后，Windows 系统后台负责恢复灯光和随屏关灯，无需再让 Lunivra 界面登录自启。关闭最后一个窗口会退出界面进程，后台继续工作。

- **恢复上次**是默认选择，记住颜色、亮度和手动关灯。
- **固定灯光**保存一份启动方案，日常调色不会替换它。
- **随屏关灯**只做临时熄灭，亮屏后恢复，不覆盖主动关灯。

首次启用、更新或关闭系统服务时，按 Windows 提示完成管理员授权。后台未运行时可在设置中重试，版本不同时显示“更新后台服务”。安装成功并确认健康后，移除属于 Lunivra 的旧登录自启项；关闭后台时，将最新配置交回用户目录。

## 更一致的控件

外观和启动灯光使用同一套下拉菜单，统一浅色、深色、圆角、选中勾号和焦点状态，支持方向键、Enter、空格与 Esc。控制范围上方由玻璃折射形成的假三角形已清除，该区域改用稳定模糊，减少滤镜运算。

启用后台会备份并关闭 OpenRGB 的开机、唤醒与休眠自动加载，避免旧配置覆盖；关闭后台时还原，原场景文件保留。颜色输出和现有校准保持不变。

## 下载与升级

下载 `Lunivra-1.0.0-beta.6-windows-x64.zip`，退出旧版后解压运行 `Lunivra.exe`。基本使用需要独立的 OpenRGB SDK v6（`127.0.0.1:6742`）与 WebView2 Runtime；开机恢复还需要预先安装名为 `OpenRGB` 的 Windows 服务。

这是未签名 Windows x64 便携 Beta，界面为简体中文，不捆绑驱动或 Runtime。源码、二进制和 SHA-256 清单对应同一提交，程序包的 `release.json` 记录构建来源。升级界面后，如设置提示更新后台，点击对应操作授权更新。

原用户配置与设备校准保留。系统后台活动数据位于 `%PROGRAMDATA%\Lunivra\data`，未启用时使用 `%LOCALAPPDATA%\OpenRGBDisplaySync`；启停交接会保留备份。

## 已验证与边界

- 隔离 Rust 测试：43 项通过，2 项硬件测试默认跳过。
- 菜单浏览器回归：17 项；服务设置回归：15 项，包括保存失败、实际状态读回、服务停止、修复、版本更新、窄窗口与无空闲轮询。
- 本机 Windows 11：安装自动启动的 LocalService 服务，确认系统会话运行且没有界面子进程；关闭客户端后仍可控灯。
- 实际检查了配置迁移、关闭后交回、重新启用、服务重启后保持手动关灯，以及恢复原有三台设备灯光；校准文件校验值一致。真实 IPC 拒绝错误凭据和未知命令。

本次没有重启 Windows，没有写设备 Flash。系统服务就绪之前的上电灯光仍由硬件决定。其他硬件兼容性尚未系统验证；历史性能记录保留其原有测试范围。

---

## English

**Let Windows restore the lights. Open the UI when you want to change them.**

Beta 6 replaces UI login startup with optional system-service recovery. Enable **开机恢复灯光** in Settings and accept the Windows administrator prompt. The low-privilege service owns startup recovery and display-linked Off; closing the managed UI exits its process while lighting continues. A successful setup removes owned legacy Lunivra login entries. Settings provides repair and backend-update actions, and disabling recovery hands the latest configuration back to the user directory.

The default policy remembers the last lighting choice, including manual Off. A fixed startup capture stays independent of daily adjustments. Display Off remains temporary. The three conflicting OpenRGB automatic profile triggers are backed up and handed off through its SDK, with restoration on disable. Shared styled dropdowns and the device-selector glass fix are included; colour conversion and existing calibration are retained.

Download the unsigned Windows x64 portable ZIP. OpenRGB SDK v6 and WebView2 Runtime are separate dependencies; boot recovery additionally needs the existing `OpenRGB` Windows service. The UI is in Simplified Chinese. Source, binary, provenance and checksums refer to the same commit.

Local checks covered real service setup, session-0 operation without UI children, authenticated IPC, data handback/re-enable, manual-Off restoration after a service restart, and restoration of the original three-device lighting state. No Windows reboot or hardware Flash write was performed. Early power-on lighting before Windows services are ready remains hardware-controlled. Other hardware remains unverified.
