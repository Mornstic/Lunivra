# Lunivra 1.0.0-beta.4

选好灯光，剩下的交给 Lunivra。Beta 4 将启动与日常灯光整理成一致的规则：默认记住上次选择，熄屏只临时关灯，主动关灯不会被自动亮屏覆盖。

启动恢复完成前，界面会保留场景记忆，待设备状态确认后再显示选中项；避免开机临时灯光清掉上次场景。该情况已加入 CI 回归。

## 这一版的交互

- **默认记住上次。** 包括颜色、亮度、各设备状态和主动关灯，无需另点保存。
- **启动设置更直接。** 设置中的“启动时灯光”可选“恢复上次”或固定使用当前灯光，替代主屏含义不直观的书签。只有固定灯光才显示更新入口；日常调色不会替换它。
- **启动行为一致。** 从开始菜单启动与登录自启使用同一规则；从托盘重新打开窗口只打开界面。暂停随屏关灯不影响启动灯光。
- **尊重主动关灯。** 随屏临时关灯与用户选择分开记录。选择“恢复上次”时，主动关灯会延续到下次启动；固定灯光则按明确选择在启动时覆盖。
- **安静保存。** 连续调整合并写盘，正常退出和结束 Windows 会话时补写。保存失败会提示，无法读取的原文件保留；不增加后台设备轮询。

已有“开机默认灯效”会迁移为固定灯光。旧配置、灯效快照和设备校色保留，颜色转换未改动。旧版无法可靠区分主动关灯与自动关灯，因此不猜测历史原因；从本版开始明确记住。

## 下载与升级

1. 下载 `Lunivra-1.0.0-beta.4-windows-x64.zip`，解压到固定目录，保留随附许可。
2. 单独运行支持 SDK v6 的 OpenRGB 服务：`127.0.0.1:6742`，并准备 WebView2 Runtime。
3. 退出旧版，再运行新 `Lunivra.exe`。需要登录自启时，到设置开启或更新启动路径。

这是未签名的 Windows x64 便携 Beta，界面为简体中文。不会自动替换已下载的旧版本，不附带 OpenRGB、驱动或 Runtime。源码 ZIP、SHA-256 清单和二进制内的 `release.json` 对应同一提交。

## 验证范围

39 项普通 Rust 回归通过，2 项专用硬件测试默认跳过。另在隔离数据目录中运行实机生命周期检查，覆盖临时关灯恢复、主动关灯后亮屏与启动、暂停联动时的固定启动灯光，并恢复三台设备的原始状态。

10 项原生窗口检查覆盖真实设置、手动启动与登录参数、重新开窗、固定策略和原有数据保留；14 项界面状态检查覆盖离线、保存失败、重试、重复操作、无轮询与 360 × 640 窗口。浅色、深色设置已检查。

没有实际重启 Windows 或让机器进入真实睡眠；启动测试使用真实进程和启动参数，电源状态切换另由受控事件路径验证。此前的长时间性能与颜色检查保持原有版本和范围，不视作本轮重新执行。

## 已知边界

当前实测 Windows 11、技嘉 Z890 GAMING X WIFI7 灯光接口和两条 ENE DRAM。其他硬件仍取决于 OpenRGB 驱动。固定启动灯光保存的是设备设置副本，不会跟随同名场景后续修改。

程序未运行时，不负责恢复或随屏联动；开机进入 Windows 前的颜色由硬件决定。文件记忆不等于硬件掉电记忆。断电或进程崩溃可能丢失尚未写完的最近一次连续调整。设备专属校色不随包分发，也不作为通用默认值。

---

## English

**Choose your light. Lunivra remembers.** Beta 4 separates the user's lighting choice from temporary display-off recovery. The default remembers the last lighting state, including explicit Off. Settings can alternatively capture fixed startup lighting; everyday adjustments do not replace it.

Scene memory is retained while startup restore is pending, and validated against the settled device state. This transition has a dedicated CI regression. Fresh manual and login launches share this policy. Reopening a tray window leaves the current lighting alone. Pausing display sync does not disable startup lighting. Continuous adjustments coalesce disk writes, with a flush at normal exit and Windows session ending; no background device polling is added. Old explicit defaults migrate to fixed lighting, while legacy files and colour calibration remain intact.

Thirty-nine ordinary Rust tests pass; two dedicated hardware tests remain skipped by default. Separate supervised hardware checks, ten native-window checks and fourteen UI-state checks cover restoration, manual Off, startup policy, offline recovery and layouts. Devices are returned to their original state. Actual Windows restart and physical sleep have not been performed.

Download the Windows ZIP, extract it to a fixed location, exit the old version and run `Lunivra.exe`. OpenRGB SDK v6 and WebView2 Runtime are required separately. This is an unsigned portable Windows x64 Beta with a Simplified Chinese UI. Source, checksums, notices and source-commit metadata accompany the release. Publishing does not automatically update an existing installation.
