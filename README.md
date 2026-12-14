<p align="center">
  <img src="docs/images/brand.svg" alt="Lunivra — Light, at ease." width="100%" />
</p>

<h3 align="center">让机箱灯光，融入日常。</h3>

<p align="center">
  <a href="#get-started"><img src="docs/images/badges/platform.svg" alt="Platform: Windows x64" /></a>
  <a href="src-tauri/Cargo.toml"><img src="docs/images/badges/stack.svg" alt="Built with Rust and Tauri" /></a>
  <a href="#get-started"><img src="docs/images/badges/sdk.svg" alt="OpenRGB SDK v6" /></a>
  <a href="LICENSE"><img src="docs/images/badges/license.svg" alt="MIT license" /></a>
  <a href="https://github.com/Mornstic/Lunivra/actions/workflows/windows.yml"><img src="https://github.com/Mornstic/Lunivra/actions/workflows/windows.yml/badge.svg?branch=main" alt="Windows build" /></a>
  <a href="https://github.com/Mornstic/Lunivra/releases/tag/v1.0.0-beta.11"><img src="docs/images/badges/status.svg" alt="Beta release" /></a>
</p>

<p align="center">
  <a href="https://github.com/Mornstic/Lunivra/releases/tag/v1.0.0-beta.11">下载 Windows Beta</a> ·
  <a href="#get-started">开始使用</a> ·
  <a href="docs/FAQ.md">使用问答</a> ·
  <a href="docs/SCENES.md">场景与配色</a> ·
  <a href="docs/PERFORMANCE.md">性能实测</a> ·
  <a href="CONTRIBUTING.md">参与贡献</a> ·
  <a href="README.en.md">English</a>
</p>

Lunivra 通过本机 OpenRGB SDK 控制兼容设备的灯光。选一个场景，让主板、风扇与内存进入合适的氛围；需要时再微调，屏幕熄灭时自动关灯。

<table>
  <tr>
    <td width="50%"><img src="docs/images/light.png?v=beta11" alt="Lunivra 浅色界面：场景、设备分组和亮度控制" width="100%" /></td>
    <td width="50%"><img src="docs/images/dark.png?v=beta11" alt="Lunivra 深色界面：同一套场景与控制" width="100%" /></td>
  </tr>
  <tr><td align="center">浅色</td><td align="center">深色</td></tr>
</table>

<p align="center"><sub>固定示例数据展示 Beta 11 界面。机箱和灯光为示意，不读取真实风扇转速。</sub></p>

> **1.0.0-beta.11** · Windows x64 便携版。需要独立运行的 OpenRGB SDK v6 和 WebView2 Runtime；本机配色已按目视效果收敛，其他设备仍需验证。

## 换一种心情

在 34 款[整机场景](docs/SCENES.md)里连续试换，随时撤销上一步。选中一条内存再调亮度，渐变会保留。Beta 11 也改进了[开机恢复](docs/STARTUP.md)，主板和风扇晚于内存就绪时，后台会继续重试一段时间。

<table>
  <tr>
    <td width="50%"><img src="docs/images/scenes-light-beta11.png" alt="浅色场景库：按氛围浏览并收藏灯光" width="100%" /></td>
    <td width="50%"><img src="docs/images/scenes-dark-beta11.png" alt="深色场景库：当前场景与收藏入口" width="100%" /></td>
  </tr>
  <tr><td align="center">按氛围挑选</td><td align="center">把喜欢的留在“我的”</td></tr>
</table>

封面表达氛围，色点表示主板与内存的目标配色。实物效果仍受灯珠、设备和校准影响。

## 日常灯光，几步就好

- **一键场景** — 34 个氛围场景，包含桃云、深海、玫瑰星云等；按自然、柔暖、流动挑选，也能保存自己的灯光。
- **收藏与试换** — 喜欢的场景收进“我的”，重开窗口仍保留；连续切换时留在列表里，方便比较。
- **分组微调** — 整机联动，或单独选择主板与风扇、内存；只显示设备支持的灯效与参数。
- **找到对应接口** — 闪灯定位后重命名接口，隐藏控制页面中不使用的接口。
- **随屏关灯** — Windows 熄屏时保存并关灯，亮屏后恢复；也可以暂停自动联动。
- **开机恢复灯光** — 系统后台负责恢复和随屏关灯；界面无需登录自启，只在调灯时打开。
- **按需打开界面** — 系统后台无需窗口或托盘；未启用后台时保留轻量托盘。支持浅色、深色和跟随系统。

<a id="get-started"></a>

## 开始使用

### 1. 准备 OpenRGB

从 [OpenRGB 官方下载页](https://openrgb.org/releases.html)获取 Windows 64 位安装版；推荐在安装向导选择 **Install System Service**，供 Windows 后台访问设备。内存及部分主板还需要按 OpenRGB 提示准备 PawnIO。安装选项见 [OpenRGB 官方安装说明来源](https://github.com/CalcProgrammer1/OpenRGB/blob/master/scripts/build-msi.ps1)。

确认 OpenRGB 已识别你的灯光设备，并提供本机 SDK：

```text
地址     127.0.0.1
端口     6742
协议     OpenRGB SDK v6
```

Lunivra 不附带 OpenRGB、设备驱动或 SDK 服务。服务端必须支持协议 v6，不能只根据 OpenRGB 的版本名称判断兼容。

### 2. 下载并打开 Lunivra

在[发行页面](https://github.com/Mornstic/Lunivra/releases/tag/v1.0.0-beta.11)下载 `Lunivra-1.0.0-beta.11-windows-x64.zip`，解压后运行 `Lunivra.exe`。这是未签名便携包；基本使用直接运行，启用开机恢复时安装可选系统服务。保留随附的许可文件。Windows 未预装 Runtime 时，请先安装 [Microsoft WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。

<details>
<summary>从源码构建</summary>

准备 Rust、Visual Studio C++ 构建工具与 WebView2 Runtime，参见 [Tauri Windows 环境说明](https://v2.tauri.app/start/prerequisites/#windows)。在仓库根目录运行：

```powershell
cargo build --locked --release --features tauri/custom-protocol --manifest-path .\src-tauri\Cargo.toml
.\src-tauri\target\release\openrgb-studio.exe
```

前端是随程序打包的静态源码，**无需 Node 或 npm 构建步骤**。可选的 `./deploy.ps1 -Run` 会安装到当前用户的本地程序目录并保留旧版备份；加上 `-Background` 仅启动托盘。

</details>

### 3. 选场景，或按设备调整

在主屏选择场景即可。启用系统后台后，关闭窗口会退出界面，灯光恢复和随屏关灯继续工作；未启用时关闭窗口保留托盘。连接断开时，先启动 SDK 服务，再点击主屏“重试连接”。

### 4. 推荐：开启“开机恢复灯光”

打开 **设置 → 开机恢复灯光**，按 Windows 提示完成管理员授权。保持默认的 **启动时灯光 → 恢复上次** 即可；希望每天使用固定配色时，再保存一份固定灯光。

设置显示“系统后台已启用，无需打开界面”后就完成了。以后只在调灯时打开 Lunivra，无需再添加登录自启。首次交接需要 OpenRGB SDK 在线；Lunivra 会备份并关闭 OpenRGB 自身的开机、唤醒和休眠自动加载，避免两套规则相互覆盖。关闭功能时会还原这些开关，保留原场景文件和用户之后更改的场景选择。

<table>
  <tr>
    <td width="50%"><img src="docs/images/settings-recovery-beta9.png" alt="Beta 9 设置示例：开机恢复灯光已启用，启动时恢复上次，随屏关灯开启" width="100%" /></td>
    <td width="50%"><img src="docs/images/settings-menu-beta9.png" alt="Beta 9 深色设置示例：统一的外观下拉菜单，支持浅色、深色和跟随系统" width="100%" /></td>
  </tr>
  <tr><td align="center">系统后台 · 无需打开界面</td><td align="center">统一菜单 · 浅色、深色、跟随系统</td></tr>
</table>

## 开机和关窗后，灯光会怎样？

| 时刻或操作 | 谁负责、会发生什么 |
| --- | --- |
| 按下电源，Windows 尚未就绪 | 硬件负责上电灯光；Lunivra 此时尚不能控制 |
| Windows 服务就绪，已开启开机恢复 | 系统后台通过 OpenRGB 恢复灯光；界面无需启动 |
| 关闭 Lunivra 窗口，已开启开机恢复 | 界面退出；后台继续恢复灯光和随屏关灯 |
| 未开启开机恢复 | 手动打开时才运行；关闭窗口保留托盘，从托盘退出后停止联动 |

**记住设置，不等于写入硬件。** Lunivra 将灯光选择保存在电脑中，由后台在 Windows 就绪后恢复。本版不写设备掉电存储，也不保证断电后立即保留同一颜色。退出程序不会主动关灯或复位设备，但程序停止后无法继续随屏联动。

“恢复上次”会保留手动关灯；“固定灯光”会在下次启动时应用固定方案。熄屏只是临时关灯，不会覆盖这两个选择。

[完整行为表 →](docs/STARTUP.md) · [常见问题与排错 →](docs/FAQ.md) · [服务实现与权限 →](docs/SERVICE.md)

## 兼容性与颜色

| 项目 | 当前情况 |
| --- | --- |
| 平台 | Windows x64；当前实测为 Windows 11 |
| 主板与风扇 | 技嘉 Z890 GAMING X WIFI7 的灯光控制接口 |
| 内存 | 两条 ENE DRAM 控制设备 |
| 其他硬件 | 尚未系统验证，取决于 OpenRGB 驱动和设备暴露的能力 |

场景色点来自发送给设备的目标配色。显示器上的 RGB 与灯珠实际发光并非天然一致，本机目视校正按当前效果保留，校正参数不作为通用默认值；设备确认收到指令也不代表光学颜色完全匹配。机箱布局和转动仅用于界面预览。[场景与配色说明 →](docs/SCENES.md) · [统一颜色输出 →](docs/COLOR.md)

## 轻量常驻，开窗时再渲染

系统后台使用 Windows 电源通知，不持续轮询设备，也不创建 WebView、窗口或托盘。启用后台后关闭窗口会退出界面进程；未启用时保留轻量托盘并销毁 WebView。

既有界面的窗口循环、交互压力和 10 分钟实测结果已保留。**开窗时仍有 WebView2 的内存开销**；测试条件、数据和限制都记录在 [性能实测](docs/PERFORMANCE.md)，不将单机结果当作所有设备的保证。

<details>
<summary><strong>启动参数与数据位置</strong></summary>

- `--background`：只启动托盘，不主动打开窗口，也不意味着恢复开机灯效。
- `--startup`：旧登录启动兼容参数；已启用系统后台时不会重复恢复。无需再手动配置登录自启。
- 未启用后台时，数据位于 `%LOCALAPPDATA%\OpenRGBDisplaySync`。启用后活动数据迁入 `%PROGRAMDATA%\Lunivra\data`，保留旧文件与备份；关闭后台时将最新配置交回用户目录。分发程序和本地部署统一使用 `Lunivra.exe`。
- 托盘中的“重启灯控服务”会请求管理员权限，操作名为 `OpenRGB` 的 Windows 服务；程序不代替服务安装。

</details>

## 开发与参与

```powershell
node --check dist/app.js
node --check dist/glass-optics.js
cargo test --locked --features tauri/custom-protocol --manifest-path .\src-tauri\Cargo.toml
python tools/check_release.py
```

Node 用于开发阶段的 JavaScript 语法和回归检查，应用运行与源码构建无需 Node。普通 Rust 测试使用独立临时数据目录；标记为 `ignored` 的硬件测试默认不运行。

| 入口 | 内容 |
| --- | --- |
| [参与贡献](CONTRIBUTING.md) | 开发方式、验证要求和硬件反馈 |
| [设计说明](docs/DESIGN.md) | 材质、交互和性能取舍 |
| [发布流程](docs/RELEASING.md) | 版本、构建与分发验证 |
| [安全说明](SECURITY.md) | 漏洞反馈与运行边界 |
| [变更记录](CHANGELOG.md) | 已实现的变化 |

欢迎反馈真实设备的兼容性、复现步骤和使用体验。分享截图或日志前，请移除序列号、私人路径和其他敏感信息。

## 许可与致谢

项目自有代码采用 [MIT](LICENSE)。字体、图标和光学实现保留各自许可，见 [第三方声明](THIRD_PARTY_NOTICES.md)。感谢 OpenRGB 提供设备控制与 SDK，也感谢 Inter、Noto Sans、Lucide 和 liquid-glass-react 的开源工作。

本项目与 OpenRGB、Apple 及所提及的硬件品牌无官方隶属关系。
