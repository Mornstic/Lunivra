# Lunivra 1.0.0-beta.10

**三十四种氛围，让灯光多一点层次。**

## 新场景，多色渐变

新增 12 款场景：桃云、深海、玫瑰星云、翡翠溪、金秋、雨夜霓虹、欧泊和远山带来内存静态渐变；烛影、松风、月潮和丝绒夜使用设备原生呼吸。原有 22 款及收藏保留。

主板与风扇提供主色，内存以逐灯颜色形成过渡。渐变选择时写入一次，呼吸交给硬件执行，没有新增轮询或软件动画循环。色点和机箱预览同步显示多色，调亮度保留渐变，保存与恢复沿用逐灯快照及统一颜色输出层。

<p align="center">
  <img src="https://raw.githubusercontent.com/Mornstic/Lunivra/v1.0.0-beta.10/docs/images/scenes-light-beta10.png" width="46%" alt="浅色：桃云、深海、玫瑰星云等新增场景">
  <img src="https://raw.githubusercontent.com/Mornstic/Lunivra/v1.0.0-beta.10/docs/images/dark.png" width="46%" alt="深色：深海渐变的机箱预览">
</p>

配图使用固定示例数据展示正式前端，封面为 AI 生成的氛围图。实际光色仍取决于设备和校准；新增渐变尚待实物目视确认。内存需支持 Static 逐灯写入，不支持时会明确报告未应用。

## 开机恢复，只让后台工作

修复启用系统后台后仍残留登录启动项的问题：安装升级和打开程序时，在确认自己的自动后台服务正常后清理旧项。旧 `--startup` 命令即使被触发，也会直接退出，不再额外常驻托盘。未启用后台时保留旧有登录启动选择；不修改其他程序的启动项或 Windows 禁用记录。

保持 **设置 → 开机恢复灯光** 开启即可，界面不必登录自启。默认“恢复上次”包含手动关灯；Windows 服务就绪前的上电灯效仍由硬件决定。

## 下载与升级

| 文件 | 用途 |
| --- | --- |
| `Lunivra-1.0.0-beta.10-windows-x64.zip` | Windows x64 便携程序，解压运行 `Lunivra.exe` |
| `Lunivra-1.0.0-beta.10-source.zip` | 同一提交的源码与许可 |
| `SHA256SUMS.txt` | 两个 ZIP 的 SHA-256 校验值 |

退出旧界面后替换程序文件，保留配置与校准。已开启系统后台的用户，请在新界面设置中点击 **更新后台服务** 并完成管理员授权；只更新界面时，旧后台会暂时禁用新增场景。

仍需独立的 OpenRGB SDK v6 和 WebView2 Runtime。本包未签名，不捆绑驱动、OpenRGB 或个人校色文件。

## 验证范围

53 项 Rust 测试通过，覆盖逐灯配色、快照精确恢复、设备能力、拒绝写入与旧启动项清理。58 项隔离场景界面检查覆盖两种主题、渐变预览、亮度调整、旧后台和滚轮；另保留菜单、主题控件、服务设置与收藏回归。测试不改写实物灯光，不把前端静止样本当成完整 CPU/GPU 或长期稳定性基准。

---

**Thirty-four atmospheres, with more depth.**

Twelve new scenes add eight static per-LED RAM gradients and four native breathing palettes. All previous scenes and favorites remain. Gradient targets use the shared colour encoder and exact snapshots; brightness adjustments preserve the gradient. A compact local atlas supplies the covers without adding a polling or animation loop.

Healthy system recovery now retires leftover login-startup entries during upgrade and launch. An obsolete `--startup` command exits without leaving a tray process; standalone choices, unrelated startup items and Windows approval records are preserved.

Replace the client and update the background service in Settings. RAM needs Static per-LED support; unsupported devices report non-application. Images use fixture data; physical colour acceptance for the new scenes remains pending. OpenRGB SDK v6 and WebView2 are required separately. This is an unsigned Windows x64 prerelease.
