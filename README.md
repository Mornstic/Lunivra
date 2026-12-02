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
  <a href="https://github.com/Mornstic/Lunivra/releases/tag/v1.0.0-beta.6"><img src="docs/images/badges/status.svg" alt="Beta release" /></a>
</p>

<p align="center">
  <a href="https://github.com/Mornstic/Lunivra/releases/tag/v1.0.0-beta.6">下载 Windows Beta</a> ·
  <a href="#get-started">开始使用</a> ·
  <a href="docs/SCENES.md">场景与配色</a> ·
  <a href="docs/PERFORMANCE.md">性能实测</a> ·
  <a href="CONTRIBUTING.md">参与贡献</a> ·
  <a href="README.en.md">English</a>
</p>

Lunivra 通过本机 OpenRGB SDK 控制兼容设备的灯光。选一个场景，让主板、风扇与内存进入合适的氛围；需要时再微调，屏幕熄灭时自动关灯。

<table>
  <tr>
    <td width="50%"><img src="docs/images/light.png" alt="Lunivra 浅色界面：场景、设备分组和亮度控制" width="100%" /></td>
    <td width="50%"><img src="docs/images/dark.png" alt="Lunivra 深色界面：同一套场景与控制" width="100%" /></td>
  </tr>
  <tr><td align="center">浅色</td><td align="center">深色</td></tr>
</table>

<p align="center"><sub>当前界面与模拟设备状态的预览。机箱为示意，不读取真实风扇转速。</sub></p>

> **1.0.0-beta.6** · Windows x64 便携版。需要独立运行的 OpenRGB SDK v6 和 WebView2 Runtime；本机配色已按目视效果收敛，其他设备仍需验证。

## 日常灯光，几步就好

- **一键场景** — 从月白、琥珀到林间、晚霞，选择预设，也能保存当前灯光为自己的场景。
- **分组微调** — 整机联动，或单独选择主板与风扇、内存；只显示设备支持的灯效与参数。
- **找到对应接口** — 闪灯定位后重命名接口，隐藏控制页面中不使用的接口。
- **随屏关灯** — Windows 熄屏时保存并关灯，亮屏后恢复；也可以暂停自动联动。
- **开机恢复灯光** — 系统后台负责恢复和随屏关灯；界面无需登录自启，只在调灯时打开。
- **安静常驻** — 关闭窗口释放界面，托盘继续工作；失焦时暂停动态预览，支持浅色、深色和跟随系统。

<a id="get-started"></a>

## 开始使用

### 1. 准备 OpenRGB

单独安装并运行 [OpenRGB](https://openrgb.org/)，启用本机 SDK 服务：

```text
地址     127.0.0.1
端口     6742
协议     OpenRGB SDK v6
```

Lunivra 不附带 OpenRGB、设备驱动或 SDK 服务。服务端必须支持协议 v6，不能只根据 OpenRGB 的版本名称判断兼容。

### 2. 下载并打开 Lunivra

在[发行页面](https://github.com/Mornstic/Lunivra/releases/tag/v1.0.0-beta.6)下载 `Lunivra-1.0.0-beta.6-windows-x64.zip`，解压后运行 `Lunivra.exe`。这是未签名便携包；基本使用直接运行，启用开机恢复时安装可选系统服务。保留随附的许可文件。Windows 未预装 Runtime 时，请先安装 [Microsoft WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。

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

在设置中开启“开机恢复灯光”，按 Windows 提示授权一次，即可安装系统后台；这需要预先安装 OpenRGB Windows 服务。启用成功后移除 Lunivra 旧的登录自启项，无需再让界面开机启动。“启动时灯光”默认恢复上次选择，包括手动关灯，也可保存固定灯光。[日常使用 →](docs/STARTUP.md) · [后台服务 →](docs/SERVICE.md)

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

已完成本机的窗口循环、交互压力和 10 分钟运行验证。**开窗时仍有 WebView2 的内存开销**；测试条件、数据和限制都记录在 [性能实测](docs/PERFORMANCE.md)，不将单机结果当作所有设备的保证。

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

Node 仅用于可选的 JavaScript 语法检查。普通 Rust 测试使用独立临时数据目录；标记为 `ignored` 的硬件测试默认不运行。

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
