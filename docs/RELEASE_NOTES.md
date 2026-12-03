# Lunivra 1.0.0-beta.9

**同一套亮度控件，两种明暗。**

## 更简洁，也更一致

亮度和速度滑杆统一为细轨道与实心白色滑块，浅色不再使用另一套描边、小横杠造型。设备亮度不同时，仍显示实际的范围数值和“拖动以统一”；调整前不会把多个设备误报为同一亮度。

<p align="center">
  <img src="https://raw.githubusercontent.com/Mornstic/Lunivra/v1.0.0-beta.9/docs/images/light.png" width="46%" alt="浅色主屏：统一后的亮度控件">
  <img src="https://raw.githubusercontent.com/Mornstic/Lunivra/v1.0.0-beta.9/docs/images/dark.png" width="46%" alt="深色主屏：相同的控件与状态表达">
</p>

配图使用示例设备数据展示正式前端。

这次也统一了场景名称的字号、间距和选中字重，并复核主屏、灯效参数、调色、场景库、设置与两个下拉菜单、场景保存/管理弹窗和接口管理等 16 组浅深色状态。原有 22 个场景、收藏、控灯指令、校色和启停策略保持不变；没有新增轮询、模糊层或动画循环。

## 下载与升级

| 文件 | 用途 |
| --- | --- |
| `Lunivra-1.0.0-beta.9-windows-x64.zip` | Windows x64 便携程序，解压运行 `Lunivra.exe` |
| `Lunivra-1.0.0-beta.9-source.zip` | 对应源码与许可 |
| `SHA256SUMS.txt` | 两个 ZIP 的 SHA-256 校验值 |

退出旧界面后替换程序文件，保留配置和校准。启用系统后台的用户，请在新版本设置中点击“更新后台服务”并完成管理员授权。需要独立的 OpenRGB SDK v6 和 WebView2 Runtime；本包未签名，不捆绑驱动或个人校色文件。

## 验证

- 检查 Chromium 实际渲染的滑杆轨道与滑块，覆盖两种主题、首页/参数两类控件，以及混合、统一、不可用三种状态。
- 16 组浅深色界面状态完成样式与截图复核，键盘调整仍能统一支持调节的设备。
- 保留场景、菜单、服务设置和滚轮的现有回归；测试使用隔离示例数据，不改写实物灯光。

---

**One slider design, in light and dark.**

Beta 9 gives brightness and speed controls the same thin track and solid white thumb in both appearances. Mixed device values remain explicit in the numeric range and accessible description. Scene caption size, spacing and selected weight now match, too.

All 22 scenes, favorites, lighting commands, calibration and lifecycle behavior are retained. Native Chromium range-style checks join Windows CI, with 16 paired UI states reviewed across the main screens, menus and dialogs. If system recovery is enabled, update the background service after replacing the client. OpenRGB SDK v6 and WebView2 are still required.
