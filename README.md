# Rui 定制矢量图形编辑器

基于开源矢量图形引擎 [TraceDraw](https://github.com/tracedraw/tracedraw) 构建的 **Rui** 定制版本，保留与上游完整的 Git 历史以支持后续低冲突持续同步升级。

## 已内置定制内容（集中收口，极小侵入）

- **统一品牌与作者**：界面标题、关于页、版权信息、Windows 文件属性与安装向导统一为 **Rui**（集中定义于 `apps/tracedraw/src/rui_brand.rs` 与 `i18n.rs`）。
- **专属 AR 图标**：全套 PNG/ICO 图标原生编译进主程序与安装程序。
- **专属国风开机动画**：启动画面加载 `assets/rui/splash.png` 并保留墨水进度条与版本号。
- **默认简体中文**：便携版与默认语言回退均为 `zh-CN`。
- **内置客户一键更新**：菜单「帮助 → 检查更新」直接指向 `lwr888666-source/rui-cdr` 的 GitHub Releases（支持 `-rui.N` 定制修订号与 SHA-256 校验），并在「工具 → 选项 → 全局 → 常规」支持填写可选的**更新下载加速前缀**（留空直连 GitHub）。

## 分支结构

- `archive/v0.19.6-rui`：旧版 `0.19.6` 完整备份（只读归档）
- `upstream`：干净跟踪官方 `tracedraw/tracedraw` 发布标签（请勿手动修改）
- `main`：Rui 日常定制开发主分支

## 后续同步上游并发布新版（3 步）

1. 同步官方新标签（例如 `v0.65.0`）：
   ```powershell
   .\scripts\sync-upstream.ps1 -UpstreamTag v0.65.0
   ```
2. 继续在 `main` 开发您的客户定制功能并提交。
3. 打标签推送，GitHub Actions 自动云端编译 Windows x64 安装包、便携包与 `SHA256SUMS.txt` 并发布为 `Latest`（客户软件内自动收到更新提醒）：
   ```powershell
   git tag v0.65.0-rui.1
   git push origin main --tags
   ```

## 开源协议

遵循上游 MIT 或 Apache-2.0 双重开源许可证，详见 `LICENSE-MIT` 与 `LICENSE-APACHE`。
