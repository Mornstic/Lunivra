# Lunivra 1.0.0-beta.8

**让日常灯光，多几种心情。**

## 八个新场景，二十二种氛围

新增 **竹影、冰川、鸢尾、陶土、绯月、潮汐、萤火、星河**。从浅竹青、冰蓝和鸢紫，到温润陶红与低亮夜色；潮汐、萤火和星河使用设备原生呼吸模式。原有场景和收藏继续保留，仍可按自然、柔暖、流动浏览。

<p align="center">
  <img src="https://raw.githubusercontent.com/Mornstic/Lunivra/v1.0.0-beta.8/docs/images/scenes-light-beta8.png" width="46%" alt="浅色场景库">
  <img src="https://raw.githubusercontent.com/Mornstic/Lunivra/v1.0.0-beta.8/docs/images/scenes-dark-beta8.png" width="46%" alt="深色场景库">
</p>

配图使用固定示例数据展示正式前端；封面表达氛围，色点表示主板和内存的目标配色。

## 这一轮的小修整

- 修复场景库滚轮无法向下浏览的问题；标题与分类保持固定，切换场景保留位置。
- 统一浅色和深色封面的比例，微调收藏按钮的点击区域、描边与反馈。
- 8 张新封面共用约 269 KiB 的本地图集，无需联网；不增加轮询或持续渲染脚本。
- 保留统一颜色输出、现有校准、开机恢复和随屏关灯逻辑。

## 下载与升级

| 文件 | 用途 |
| --- | --- |
| `Lunivra-1.0.0-beta.8-windows-x64.zip` | Windows x64 便携程序，解压运行 `Lunivra.exe` |
| `Lunivra-1.0.0-beta.8-source.zip` | 对应源码和许可 |
| `SHA256SUMS.txt` | 两个 ZIP 的 SHA-256 校验值 |

退出旧界面后替换程序文件，保留原配置与校准。**已启用开机恢复的用户，请在设置中点击“更新后台服务”，完成 Windows 管理员授权。** 旧后台更新前，相应的新场景会暂时不可用；已有场景可继续使用。更新不会自动启用或关闭开机恢复。

需要独立运行的 OpenRGB SDK v6 和 WebView2 Runtime。本包未签名，不捆绑 OpenRGB、驱动或个人校色文件。系统后台就绪前的上电灯效由设备固件决定。

## 验证范围

47 项隔离 Rust 测试通过，2 项硬件测试默认跳过；新场景检查了实际 SDK 指令的模式、颜色、原生亮度和内存软件亮度。正式前端通过 38 项隔离交互检查，并另测浅深主题与两种窗口尺寸下的真实 Chromium 滚轮输入。界面截图使用示例数据；新增配色仍需实物目视确认。

---

**Eight new scenes. A collection that feels better to browse.**

Beta 8 expands Lunivra to 22 scenes with Bamboo Shade, Glacier, Iris, Terracotta, Crimson Moon, Tides, Fireflies and Milky Way. It fixes collection wheel scrolling, preserves your position when changing scenes, matches cover proportions across appearances and refines favorite controls. The new local atlas adds about 269 KiB, with no polling or continuous rendering loop.

Existing scenes, favorites, calibration and lighting lifecycle behavior are retained. If system recovery is enabled, update the background service in Settings after replacing the client. This unsigned Windows x64 Beta requires a separate OpenRGB SDK v6 server and WebView2. New palettes have protocol-level regression coverage and still need physical colour observation.
