# Lunivra 1.0.0-beta.7

**换一种心情，换一组灯光。**

## 更值得慢慢挑的场景

场景库扩展为 14 个氛围场景，新增 **青瓷、樱雪、砂金、极光**。按「自然、柔暖、流动」浏览，把喜欢的点亮心形收进「我的」；收藏会在重开窗口后保留。「我的」也包含自己保存的场景。

选择后继续留在场景库，保留分类与浏览位置，方便接着比较。当前灯光和选中标记一起更新，需要调亮度或单独调整设备时，点击「查看灯光」即可。

<p align="center">
  <img src="https://raw.githubusercontent.com/Mornstic/Lunivra/v1.0.0-beta.7/docs/images/scenes-light-beta7.png" width="46%" alt="浅色场景库">
  <img src="https://raw.githubusercontent.com/Mornstic/Lunivra/v1.0.0-beta.7/docs/images/scenes-dark-beta7.png" width="46%" alt="深色场景库">
</p>

配图使用固定示例数据展示实际前端。封面表达氛围，色点表示主板和内存的目标色；实物发光与屏幕示意可能不同。

## 更协调的界面

- 保留机箱预览，重新安排机箱、场景、亮度与设备设置的比例；原窗口内完整露出常用操作。
- 精修深浅主题、分段选择、滑杆、菜单和文字层级，减轻深色银边与浮雕感。
- 场景照片与调色面保持清晰，浮动导航保留适度透明感；减少透明度、强制颜色与键盘焦点继续有对应表现。
- 收藏只保存界面偏好，不发送控灯指令、不增加后台轮询。持续调亮度时跳过未改变的场景 DOM，界面不再加载原来的 SVG 光学辅助脚本。

新场景沿用现有统一颜色输出。极光使用设备支持的呼吸模式；不支持时会明确报告未应用。既有颜色校准、开机恢复和随屏关灯策略保留。

## 下载与升级

| 文件 | 用途 |
| --- | --- |
| `Lunivra-1.0.0-beta.7-windows-x64.zip` | Windows x64 便携程序，解压运行 `Lunivra.exe` |
| `Lunivra-1.0.0-beta.7-source.zip` | 对应源码及许可 |
| `SHA256SUMS.txt` | 两个 ZIP 的 SHA-256 校验值 |

退出旧界面后替换程序文件，保留原有配置与校准。**已启用开机恢复的用户，请在新版本设置中点击「更新后台服务」并完成 Windows 管理员授权。** 旧后台更新前，四个新场景会暂时不可用；已有场景仍能继续使用。更新界面不会自动启用或关闭开机恢复。

这是未签名的 Windows x64 Beta，界面为简体中文。需要独立的 OpenRGB SDK v6 和 WebView2 Runtime；不捆绑驱动。程序包的 `release.json` 记录版本、源码提交和构建来源，随包保留依赖许可。

## 验证与边界

- 隔离 Rust 测试：47 项通过，2 项硬件测试默认跳过；新场景验证了模式、原生亮度和内存软件亮度的 SDK 指令。
- 正式前端的隔离交互检查：26 项，包括分类、收藏跨窗口重载、保存失败、连续切换、旧后台兼容、键盘、深浅主题和窄窗口。
- 菜单回归 17 项、服务设置回归 15 项通过。Windows CI 对发布提交执行检查、测试、构建与许可打包。

本轮未逐一对四个新场景做实物目视校色，也未进行 Windows 重启或设备 Flash 写入。其他硬件兼容性仍待验证；短时前端空闲检查不替代原生 GPU 或长期常驻测量，历史性能数据保留原有测试范围。

---

## English

**A new mood, a different light.**

Beta 7 brings a larger, more inviting scene collection with 14 atmospheres. **Celadon, Sakura, Sand and Aurora** join the existing scenes. Browse by mood, keep favorites in **我的**, and continue comparing scenes without leaving the collection or losing your scroll position. Favorites survive reopening the window and do not send lighting commands.

The case illustration remains central, with a better balance between preview, scenes and controls. Light and dark surfaces, sliders, menus and typography receive a refinement pass. The floating selector keeps restrained translucency; images and exact color controls stay clear. Unchanged scene DOM is skipped during brightness adjustments, and the former SVG optical helper is no longer loaded.

Download the Windows x64 portable ZIP, exit the old UI and replace the program files. Keep your configuration and calibration. **If boot recovery is enabled, open Settings and choose 更新后台服务 to update the Windows service.** The four new scenes remain unavailable until the connected backend provides their palette capabilities. Existing startup, display-linked lighting and color conversion policies are retained.

The unsigned Beta requires OpenRGB SDK v6 and WebView2 Runtime separately. The UI remains in Simplified Chinese. Source and binary archives correspond to the same release commit; provenance and license notices are included.

Validation includes 47 passing isolated Rust tests, 26 frontend integration checks, 17 menu checks and 15 service-settings checks. Two hardware tests are skipped by default. The four new palettes have not yet received individual physical color acceptance; screenshots use example data. No Windows reboot or hardware Flash write was performed, and historical performance measurements retain their original scope.
