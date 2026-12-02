# 登录时启动

设置 → **登录时启动**：登录 Windows 后，Lunivra 静默进入托盘。新用户默认关闭；现有用户保留原来的选择。开关不依赖 OpenRGB 连接，也不申请管理员权限。

主屏书签保存的是**开机默认灯效**，与登录自启分别管理。登录启动时优先恢复默认灯效，没有默认时尝试上次保存的开灯状态；仍遵守随屏关灯和暂停联动。OpenRGB SDK 服务需独立启动，Lunivra 的自启开关不会安装或启用该服务。

## 状态与恢复

- 打开设置、从其他窗口返回时读取系统实际状态，不持续轮询，也不把自启状态写入偏好文件。
- Windows 已禁用的启动项会显示提示。点击“在 Windows 中管理”进入系统“启动应用”，启用后返回即可刷新。应用不会改写 Windows 的禁用标记，也不会通过改名绕过它。
- 便携版请解压到固定目录后再启用。移动程序后，设置会提示更新启动位置；开启开关即可更新。请保留旧目录，直到更新完成。
- 读取或保存失败会在该设置旁显示原因，支持重试；未确认成功时不显示为已启用。
- 本地部署脚本使用 `%LOCALAPPDATA%\Programs\Lunivra\Lunivra.exe` 并创建开始菜单快捷方式。现有启动项更新路径时保留名称，以保留 Windows 对它的启用/禁用决定。该脚本不默认开启自启，也不自动升级已下载的便携版。

## 实现与验证边界

启动命令为带引号的当前程序路径及 `--startup`，存于当前用户的 `Software\Microsoft\Windows\CurrentVersion\Run`。旧名称 `OpenRGBDisplaySync`、`OpenRGBStudio` 仅在可确认属于本程序时处理；其他程序的值不改动。写入后重新读取确认结果。系统启动应用状态采用保守读取，遇到无法识别的状态交由 Windows 设置处理。

Rust 回归使用独立测试注册表键，覆盖启用/关闭、中文和带空格路径、迁移、移动程序、外部禁用以及无关启动项保留。真实登录与 OpenRGB 服务启动先后仍受 Windows 环境影响；不以注册表测试代替重启验证。

参考：[Microsoft Run and RunOnce](https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys) · [Windows 启动应用管理](https://support.microsoft.com/en-us/windows/experience/startup-boot/configure-startup-applications-in-windows)。Windows 可延迟登录启动项，不能保证程序在桌面出现前就已完成恢复。
