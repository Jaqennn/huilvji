# CLAUDE.md

本项目的完整 AI 协作与发版规范维护在根目录 [`AGENTS.md`](AGENTS.md)，以下为核心必守规则（请与 `AGENTS.md` 保持同步）：

## 协作与修 Bug 纪律
- 收到报错或用户反馈时，先排查并用大白话解释根因、给出定位与修改方案，经用户确认后再改代码。
- 严格控制改动边界，不破坏既有 UI 入口与已验证功能。
- 涉及核心修复时优先出 CI 测试包复测，验证通过后再升级版本号发正式版。

## 发版与中文日志规则
- 根目录 [`CHANGELOG.md`](CHANGELOG.md) 是更新日志与环境适配记录的唯一中文维护源，不再维护额外分散的 release-notes 文件。
- 每次发版按「**问题现象 / 涉及环境与版本 / 解决方式**」写清中文段落，保留实测 Windows 版本与 DPI 信息。
- 更新 `Cargo.toml` 版本号与 `CHANGELOG.md` 后，优先以 `release: x.y.z` 作为 commit message 推送到 `main`（不要同时手动打 `vx.y.z` Tag），由 `Build` 全绿后自动触发 `release.yml` 提取中文正文并发布；亦支持直接推送与版本号一致的 `vx.y.z` Tag 触发发布。

## 项目专属约束
- 坚持纯 Rust 轻量单文件便携架构，不引入 WebView2 / Electron / 大型内嵌字体。
- 保留并提交 `Cargo.lock`，严禁提交 `.cargo/config.toml` 等本地镜像配置。
- Release 固定资产名为 `huilvji-windows-x64.zip`（内含 `汇率计.exe`），配置结构保持向后兼容。
- 详见 [`AGENTS.md`](AGENTS.md)。
