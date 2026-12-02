# Lunivra 1.0.0-beta.5

设置菜单与应用保持一致，控件更清楚。

## 这一版

- **统一展开菜单。** 外观与启动灯光共用一套下拉组件，统一浅色、深色、圆角、字体、选中勾号与焦点状态。展开后不再显示 Windows 默认的白底灰条菜单。
- **完整键盘操作。** 方向键选择，Enter 或空格确认；Esc 先取消菜单，再次按下才关闭设置。点击外部、切换窗口或滚动时关闭菜单，禁用和保存状态与实际设置同步。
- **清除假箭头。** 控制范围上方的三角形是机箱边缘被玻璃折射后的变形，并非按钮。该处改为稳定的柔和模糊，略微拉开与机箱底部的距离，保留玻璃材质并减少滤镜运算。

灯效、颜色校正、启动规则和原有用户数据不变。

## 下载与升级

下载 `Lunivra-1.0.0-beta.5-windows-x64.zip`，解压到固定目录，退出旧版本后运行 `Lunivra.exe`。OpenRGB SDK v6（`127.0.0.1:6742`）与 WebView2 Runtime 需独立准备。若更换程序位置，在设置中更新登录自启路径。

这是未签名 Windows x64 便携 Beta，界面为简体中文，不包含 OpenRGB、驱动或 Runtime。源码包、SHA-256 清单和程序包内的 `release.json` 对应同一提交。发布不会自动替换本机旧版本。

## 验证

菜单增加浏览器回归，覆盖 17 项键盘、指针、状态与位置检查；完整设置页另检查浅色、深色、启动灯光菜单、360 × 640 窗口及高对比状态。对比玻璃折射与普通模糊确认假箭头来源。场景记忆回归和 Rust 检查纳入 CI。

之前的灯效生命周期、硬件和性能记录保持各自版本与范围，不将它们描述为本次重新完成。未实际重启 Windows。

---

## English

**Consistent menus, clearer controls.** Beta 5 gives both settings dropdowns one shared combobox component, with matched light/dark surfaces, typography, rounded options, selection checkmarks and focus treatment. Keyboard, pointer, cancellation, pending state and viewport placement have dedicated browser coverage.

The triangle above the device selector was a background case edge distorted by glass displacement, not an action. That surface now uses stable native blur and a small separation from the case illustration, retaining its material while reducing filter work.

Lighting output, calibration, startup policy and existing user data are unchanged. Download and extract the Windows ZIP, exit the old version and run `Lunivra.exe`. OpenRGB SDK v6 and WebView2 Runtime are required separately. This is an unsigned portable Windows x64 Beta with a Simplified Chinese UI. Source and checksums accompany the release; existing installations require a manual update.
