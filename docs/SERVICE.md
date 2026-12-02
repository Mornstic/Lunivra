# Windows 灯光后台

## 设计决定

“开机恢复灯光”由一个可选 Windows 服务完成。界面只负责交互，通过同一后台调灯；不依赖用户登录、托盘或 WebView。首次设置需要 Windows 管理员授权，默认不安装。颜色转换、场景与设备驱动沿用既有实现。

| 部分 | 职责 |
| --- | --- |
| `Lunivra.exe` | 用户界面、安装/更新入口；服务启用后仅作为客户端 |
| `LunivraLighting` | 自动启动的独立服务，LocalService 低权限账户，启动恢复、随屏关灯、灯光记忆 |
| `OpenRGB` | 独立硬件驱动/SDK Windows 服务，作为依赖；不由 Lunivra 安装或替换 |

托盘中的“重启灯控服务”会等待操作结果；重启 OpenRGB 后，重新启动此前正在运行的 Lunivra 后台，不改写 OpenRGB 服务的启动类型或故障恢复策略。

系统服务并不提供断电记忆。Windows 就绪之前的灯光由硬件决定。本实现不调用保存到硬件 Flash 的操作。

## 与 OpenRGB 交接自动规则

OpenRGB 可自行加载开机、唤醒与休眠配置，会覆盖另一个后台的灯光恢复。启用 Lunivra 时，通过官方 SDK 读取并备份 ProfileManager 中这三项开关，只将其 `enabled` 置为关闭并保存，不修改场景名称、ON/OFF 文件、设备参数或驱动服务配置。备份位于受保护的 `openrgb-automation.json`。关闭时按备份还原；如果用户期间自行修改了对应场景名称，则保留用户的新选择。更新与重复启用不会把已关闭的开关误存为原始设置。

交接需要 OpenRGB SDK 在线且支持设置 API，无法确认时安装报告失败并尝试回退；不会假装已有唯一后台。

## 运行与权限

服务程序固定安装到 Windows Program Files 下的 `Lunivra\Lunivra.Service.exe`。配置位于 ProgramData 下的 `Lunivra\service.json`，活动数据在 `Lunivra\data`。使用 Windows Known Folder API，不依赖交互用户的环境变量定位服务文件。

程序目录仅管理员/SYSTEM 可写。服务配置对安装用户和 LocalService 只读，活动数据允许二者修改。当前 Beta 每台电脑由一个 Windows 账户管理；其他账户不会自动接管配置。

界面通过仅绑定 `127.0.0.1` 的随机端口连接，消息使用有上限的长度前缀和固定命令集合，并验证随机凭据。凭据只存于受保护的本机服务配置，不写日志、不随包分发。该接口不提供执行任意程序、读写任意路径或公开网络访问的能力。

服务不会创建 WebView、窗口或托盘。电源通知直接交付服务控制处理器。事件推送连接阻塞等待通知，断线后才有限间隔重连；设备启动恢复有界重试，不持续轮询 SDK。请求并发数、订阅数和消息大小均有上限。

## 安装、交接与回退

1. 由正在运行的客户端补写灯光记忆，并请求 Windows 授权。
2. 校验路径、已有服务归属和独立 OpenRGB 服务，备份配置与旧服务程序。
3. 首次启用时迁移旧用户数据；更新已启用的服务时保留中央活动数据。
4. 使用低权限账户启动服务，确认 IPC 就绪后才报告成功、移除属于 Lunivra 的旧登录自启项。
5. 失败时尝试恢复旧程序、服务配置与运行状态，向设置页报告失败；不静默转为第二个控灯后台。

关闭功能先停止服务和补写数据，再将最新配置交回用户目录，将服务改为手动启动并标记禁用。服务记录和备份保留用于恢复，关闭操作不改变当前硬件灯光。

升级客户端不会悄悄提权更新系统文件；设置中会显示“更新后台服务”，再次授权即可更新。管理操作期间避免并发发出其他控灯命令。所有日常控灯、场景和偏好写入走同一个服务引擎；后台断开时明确报告错误，避免两套引擎争抢硬件。

## 验证边界

CI 覆盖消息边界、鉴权、命令限制、灯光生命周期及设置交互。真实机器的服务安装、数据交接、关闭界面后继续工作等结果以相应发行说明为准。CI 不具备本机 RGB 硬件；未重启 Windows 的检查不能表述为已完成冷启动验收。

参考：[Windows service startup](https://learn.microsoft.com/en-us/windows/win32/services/service-startup) · [Power notifications for services](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerpowersettingnotification)。
