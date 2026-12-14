# Lunivra 1.0.0-beta.11

**放心试几种灯光，再把喜欢的那一款调到刚好。**

在「全部场景」里从桃云切到深海，列表会停在原处。想再比较一次，点「回到桃云」就能恢复上一步。想让一条内存暗一点，选中它再调亮度，原有渐变会保留。

<p align="center">
  <img src="https://raw.githubusercontent.com/Mornstic/Lunivra/v1.0.0-beta.11/docs/images/scenes-light-beta11.png" width="46%" alt="整机场景中选中深海，可一键回到桃云">
  <img src="https://raw.githubusercontent.com/Mornstic/Lunivra/v1.0.0-beta.11/docs/images/dark.png" width="46%" alt="深色界面的机箱预览、目标颜色和亮度">
</p>

## 换场景，更顺手

- **操作范围看得见。** 内置场景用于整机，亮度标签标明当前调节的设备。内存编号与分组控件分开排列，浅色、深色下都能看清当前选择。
- **微调后仍认得原配色。** 仅亮度变化且读回的配色与灯效一致时，界面会保留场景名并标注「已调亮度」。调色板会提醒你，手动选色将替换渐变。
- **切换时少些打扰。** 成功后直接更新选中标记。部分设备未应用时，场景页会说明情况。列表复用现有卡片，弹窗遮住机箱时暂停预览动画。

## 主板晚一点就绪，也能恢复

开机时，如果 OpenRGB 先识别内存，后台会在有限时间内继续等待主板和风扇，并补上未恢复的灯光。手动调灯会结束这次等待，避免稍后覆盖你的选择。仍有设备未恢复时，可以在首页点「重试恢复」。

## 下载与升级

| 文件 | 用途 |
| --- | --- |
| [Windows x64 便携包](https://github.com/Mornstic/Lunivra/releases/download/v1.0.0-beta.11/Lunivra-1.0.0-beta.11-windows-x64.zip) | 解压后运行 `Lunivra.exe` |
| [源码包](https://github.com/Mornstic/Lunivra/releases/download/v1.0.0-beta.11/Lunivra-1.0.0-beta.11-source.zip) | 同一提交的源码、文档与许可 |
| [SHA256SUMS.txt](https://github.com/Mornstic/Lunivra/releases/download/v1.0.0-beta.11/SHA256SUMS.txt) | 两个压缩包的 SHA-256 校验值 |

退出旧界面后替换程序，保留原配置。**已启用「开机恢复灯光」的用户，请在新版设置中点击「更新后台服务」并完成管理员授权**，让开机恢复修复生效。系统后台启用后，登录时无需打开界面。

便携包未签名。需另备 OpenRGB SDK v6 和 WebView2 Runtime。配图使用固定示例数据，机箱预览仅供参考。34 款场景和现有校色方式均保留，具体灯效取决于设备支持。

---

### English

**Try several scenes in place, undo the last change and fine-tune one memory module without losing its gradient.** The gallery keeps its position and reuses existing cards. Brightness controls identify their target, and the case preview pauses behind dialogs. Boot recovery now retries late motherboard and fan detection for a limited time. Manual lighting changes take priority.

Extract the unsigned Windows x64 package and open `Lunivra.exe`. If boot recovery is enabled, choose **更新后台服务** in Settings and approve the administrator prompt to update the service. OpenRGB SDK v6 and WebView2 Runtime are separate requirements. Screenshots use example data. The UI is in Simplified Chinese.
