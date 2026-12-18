# AI Agent 协作与发版规范（汇率计 / `huilvji`）

本仓库欢迎任何 AI 编程工具（Antigravity / Claude Code / Codex / GPT / Cursor 等）协作维护。排查问题、修改代码或发布新版本时，请严格遵守以下规范。

## 1. 日常协作与修 Bug 纪律

1. **先定位、后动手**：收到报错或真实用户反馈时，先做代码排查，**用大白话向用户解释根因**，并输出清晰的问题定位（文件路径、函数、行号）与修改方案，**经用户确认后再修改代码**。
2. **最小改动、不误伤既有功能**：修改时严格聚焦本次范围，严禁擅自改动、删除或重构无关的既有 UI 入口与已验证通过的核心功能。
3. **先验证、再发正式版**：涉及核心逻辑、汇率解析、持久化或 Windows 平台 API 的改动，优先通过 `Build` 工作流产出测试包供真机复测；**实测确认通过后**，再升级版本号并发布正式版。
4. **诚实汇报验证边界**：本地未实际跑过的测试/编译绝不宣称通过，明确区分「本地已验证」「CI 自动化验证」「待真机/用户复测」。

## 2. 更新日志规范（单一维护源）

- **唯一维护源**：根目录 [`CHANGELOG.md`](CHANGELOG.md) 是中文更新日志与环境适配记录的唯一维护源，不再在其他目录重复维护零散发布说明文件。
- **中文结构化写法**：每次发版在 `CHANGELOG.md` 顶部新增 `## <x.y.z>` 段落，每项更新按以下三要素用中文写清，重点沉淀实测环境与版本号：
  - **问题现象**：客观描述复现路径、报错表现或故障断点。
  - **涉及环境与版本**：写明实测 Windows 版本、DPI 缩放、架构及复测结论（通用改动写「全环境通用」）。
  - **解决方式**：清晰说明根因定位与关键实现方案。

## 3. 正式发版流程

1. 确保所有功能与修复提交已在 `main` 上通过 CI（`.github/workflows/build.yml`）全部构建与单元测试。
2. 在 [`Cargo.toml`](Cargo.toml) 的 `[package].version` 中升级版本号（同步检查 `Cargo.lock`）。
3. 在 [`CHANGELOG.md`](CHANGELOG.md) 顶部补齐对应 `## x.y.z` 中文段落，并运行本地预检：
   ```bash
   python tools/extract_changelog.py --self-test
   python tools/extract_changelog.py CHANGELOG.md x.y.z \
     --app-name "汇率计" \
     --repo "Jaqennn/huilvji" \
     --asset "huilvji-windows-x64.zip" \
     --upgrade-note "解压后直接替换 汇率计.exe 即可，自动保留原有配置与缓存。"
   ```
4. 触发正式发版（二选一，**切勿同时操作两种方式导致重复触发**）：
   - **推荐方式（CI 门禁自动发版）**：以 **`release: x.y.z`** 作为 commit message 提交并推送到 `main`（不要手动打 tag）；`Build` 全绿后自动触发 `.github/workflows/release.yml`，校验 `CHANGELOG.md`、构建 `huilvji-windows-x64.zip`、计算 `SHA-256`，自动创建 `vx.y.z` Tag 与 GitHub Release。
   - **标签触发方式**：在 `Cargo.toml` 与 `CHANGELOG.md` 就绪后，直接推送与版本号一致的 `vx.y.z` Tag（也可在 Actions 页面手动运行 `Release` 并勾选 `dry_run` 仅演练打包）。

## 4. 项目专属工程红线

- **轻量单文件原则**：保持纯 Rust 原生渲染（`eframe` / `egui` + `ureq`），严禁引入 WebView2、Electron、Node.js 或内嵌大型字体文件，保持单文件绿色便携形态与低内存占用。
- **构建与依赖锁**：保留并提交 `Cargo.lock`（应用二进制 crate）；**禁止提交 `.cargo/config.toml` 或国内镜像源配置**，避免影响 GitHub Actions 构建。
- **产物与配置兼容**：
  - GitHub Release 主产物固定命名为 `huilvji-windows-x64.zip`（确保 README 中 `releases/latest/download/huilvji-windows-x64.zip` 永久有效），包内单文件名为 `汇率计.exe`（与 `build.rs` 中 `OriginalFilename` 一致）。
  - 修改 `AppConfig` / `RatesCache` 结构时必须保留 `#[serde(default)]` 与字段向后兼容，确保用户替换 `汇率计.exe` 升级时不丢失既有 `config.json` 与 `rates_cache.json`。
