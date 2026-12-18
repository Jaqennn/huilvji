<div align="center">

# 汇率计 (`huilvji`)

**免费开源、无广告的 Windows 原生单文件桌面汇率换算工具。** 像 Windows 自带计算器一样随手点开即算，纯 Rust 原生渲染，不依赖 WebView2 / Electron，解压即可运行。

[直接下载](https://github.com/Jaqennn/huilvji/releases/latest/download/huilvji-windows-x64.zip) · [下载与使用](#下载与使用) · [恢复原样](#恢复原样卸载) · [常见问题](#常见问题) · [更新日志](CHANGELOG.md)

</div>

## 解决什么问题

- **海淘 / 跨境比价不想反复开网页**：浏览器查汇率广告多、切标签麻烦，汇率计适合直接固定在任务栏，点开键盘就能输入。
- **需要边算总价边换算**：买多件商品或加运费时（如 `19.9*3+12`），无需在计算器和汇率工具之间来回复制，直接在金额框里写四则算式即可实时换算。
- **不想为了小工具装几百 MB 运行时**：不打包 Chromium / Electron，也不依赖系统 WebView2，单文件约 4.4 MB（压缩包约 2.3 MB），启动快、内存占用低。

## 核心特点

- **免费开源、零隐私风险**：MIT 开源协议，无广告、无账号登录、无统计埋点，除向公开汇率接口拉取汇率 JSON 外不上传任何本地数据。
- **多币种同屏双向换算**：默认展示人民币（`CNY`）、美元（`USD`）、日元（`JPY`）、土耳其里拉（`TRY`），点击任意一行即可输入，其余币种实时联动。
- **开窗即输 & 算式直算**：启动自动聚焦并全选上次使用的货币输入框；按 `Esc` 一键清空；支持 `+` `-` `*` `/`、括号及全角符号（`＋` `－` `×` `÷`），按 `Enter` 原地结算为纯数字。
- **60 种全球主流货币**：点击顶栏 `+` 支持按中文名、英文名或 ISO 代码（如 `JPY`、`欧元`、`Won`）实时筛选添加，支持上移/下移排序、移除和一键复制纯数字结果。
- **双源免 Key 汇率 + 离线降级**：启动立即加载本地缓存（首次使用内置基准汇率），后台 5 秒超时拉取 `open.er-api.com`，失败自动切换 `fawazahmed0/currency-api`，断网静默降级不弹窗。
- **Windows 原生质感 & 便携免安装**：自动跟随 Windows 浅色/深色主题（也可手动切换）、动态加载系统微软雅黑字体（不打进 `.exe`）、支持窗口置顶、记忆窗口位置与尺寸、配置优先存放在 `.exe` 同级目录（无写权限时自动回退到 `%LOCALAPPDATA%\Huilvji`）。

## 能做什么 / 不能做什么

| 场景 / 功能 | 是否支持 | 说明 |
| --- | --- | --- |
| 多币种实时同步换算（60 种主流法币） | ✅ 支持 | 点击任意币种输入数字即可联动所有已添加币种 |
| 输入框内直接四则运算（含括号与全角符号） | ✅ 支持 | 如输入 `19.9*3` 或 `(120+35)/2`，按 `Enter` 原地转为纯数字 |
| 离线使用与断网容灾 | ✅ 支持 | 断网时自动沿用上次本地缓存或内置基准汇率，状态栏明确标示 |
| 绿色便携运行（U 盘 / 任意目录） | ✅ 支持 | 不写注册表，配置 `config.json` 与缓存 `rates_cache.json` 随程序同目录保存 |
| 历史汇率走势图 / K 线 / 到价提醒 | ❌ 不支持 | 定位为轻量桌面即算工具，不提供行情图表或后台常驻监控 |
| 实时银行现汇卖出价 / 现钞买入价 | ❌ 不支持 | 数据来自公开参考中间价 API，仅供日常估算参考，不作为交易结算依据 |
| 加密货币（BTC / ETH 等）换算 | ❌ 不支持 | 当前仅内置 60 种主流法定货币 |
| macOS / Linux / Windows ARM64 / Win7 | ❌ 不支持 | 当前正式构建仅面向 Windows 10 / 11（64 位 `x86_64`） |

## 支持的环境与已实测清单

- **支持**：Windows 10 / Windows 11（64 位 `x86_64`）。
- **不支持**：Windows 7 / 8、32 位 Windows、Windows ARM64、macOS、Linux。

| 环境 | 软件版本 | 验证类型 | 状态与说明 |
| --- | --- | --- | --- |
| Windows x64（MSVC 工具链） | `0.1.0` | 自动化单测 + Release 编译 | ✅ 表达式解析与格式化测试全部通过，产出单文件 `huilvji.exe` |
| Windows 10 / 11 桌面实机（100%–200% DPI） | `0.1.0` | 实机体验反馈收集 | 欢迎通过 [Issues](https://github.com/Jaqennn/huilvji/issues) 反馈你的系统版本与缩放比例表现 |

## 下载与使用

### 方式一：直接下载正式版（推荐）

1. 点击 **[下载最新版 huilvji-windows-x64.zip](https://github.com/Jaqennn/huilvji/releases/latest/download/huilvji-windows-x64.zip)**（或打开 [Releases 页面](https://github.com/Jaqennn/huilvji/releases/latest) 下载 Assets 中的 `huilvji-windows-x64.zip`，**不要下载底部的 `Source code`**）。
2. 解压压缩包，得到单个绿色可执行文件 **`汇率计.exe`**。
3. 把 `汇率计.exe` 放到任意固定文件夹，双击即可使用；建议右键任务栏图标选择「固定到任务栏」，随用随开。

> **关于 Windows SmartScreen 提示**：由于个人开源软件未购买商业 EV 代码签名证书，首次双击时 Windows Defender 可能会弹出「Windows 已保护你的电脑」。如确认是从本仓库官方 Releases 下载且 SHA-256 与发布页一致，点击「更多信息」→「仍要运行」即可。

可选：在 PowerShell 中核对压缩包 SHA-256（与 Release 页面底部的校验值比对）：

```powershell
Get-FileHash .\huilvji-windows-x64.zip -Algorithm SHA256
```

### 方式二：从源码自行编译（开发者）

需要本机已安装 Rust（1.85+，MSVC 工具链）：

```powershell
git clone https://github.com/Jaqennn/huilvji.git
cd huilvji
cargo test --locked
cargo build --release --locked
```

编译完成后，产物位于 `target\release\huilvji.exe`（可按需重命名为 `汇率计.exe`）。

## 恢复原样（卸载）

汇率计不安装系统服务、不写入注册表、不修改任何系统设置。如需彻底移除：

1. 关闭程序，直接删除 `汇率计.exe` 以及同目录下的 `config.json` 和 `rates_cache.json`。
2. 如果你曾把程序放在只读目录（例如 `C:\Program Files`）运行，一并删除 `%LOCALAPPDATA%\Huilvji` 文件夹即可完全清空残留。

## 和其他方案对比

| 方案 | 优点 | 缺点 / 局限 |
| --- | --- | --- |
| 网页 / 搜索引擎换算 | 无需下载，跨平台 | 每次要切浏览器，常夹带广告，多币种同时对比和算式运算不便 |
| Windows 自带计算器（货币模式） | 系统内置，免下载 | 一次只能两币种互换，不支持自定义多币种同屏列表与一键排序 |
| 商业桌面工具 / Electron 应用 | 界面花哨或跨平台 | 常见几十至上百 MB 体积、启动慢、部分带广告或付费订阅 |
| **汇率计（本项目）** | 免费开源、~4.4 MB 单文件秒开、多币种同屏 + 四则算式、绿色便携 | 仅支持 Windows x64，不提供历史汇率图表或银行实时挂牌买卖价 |

## 常见问题

**我的电脑是 Windows 10 / Windows 11，能直接用吗？**
只要是 64 位（x64）Windows 10 或 Windows 11 即可直接运行，无需安装 .NET、Node.js 或 WebView2 运行时。

**发布页里有很多文件，我应该下载哪一个？**
只需下载 Assets 里的 **`huilvji-windows-x64.zip`**，解压后运行里面的 `汇率计.exe`。下面的 `Source code (zip)` 和 `Source code (tar.gz)` 是给开发者看的源代码，普通用户不要下载。

**双击时提示「Windows 已保护你的电脑」安全吗？**
这是 Windows 对未购买商业签名证书的新软件的常规提醒。本仓库代码完全开源且正式包由 GitHub Actions 从公开源码自动编译，你可以核对 Release 页面附带的 SHA-256，或直接用 `cargo build --release` 自行编译。

**断网了或者汇率接口暂时访问不了怎么办？**
软件启动时会优先读取本地 `rates_cache.json` 缓存并立刻可用，后台线程 5 秒超时拉取主接口 `open.er-api.com`，若失败自动切换到备用接口 `fawazahmed0/currency-api`。两个接口均不可达时会静默保持离线缓存（首次运行使用内置基准汇率），不会弹窗打断输入；网络恢复后点击顶栏刷新按钮即可同步。

**配置文件保存在哪里？换电脑或放 U 盘怎么迁移？**
程序启动时会优先检测 `.exe` 所在目录是否可写：可写时直接将 `config.json`（常用币种、排序、置顶与窗口位置等）和 `rates_cache.json` 保存在同级目录，整目录拷走即可迁移；若放在 `Program Files` 等只读目录，则自动回退保存在 `%LOCALAPPDATA%\Huilvji`。

**汇率数据多久更新一次？能用来做外汇交易或财务报销结算吗？**
公开免费接口通常按日更新参考中间价，状态栏会显示本地同步时间。数据仅供日常消费估算与比价参考，银行实际扣款会包含卡组织/银行点差与手续费，请勿直接作为结算凭证。

**以后会收费吗？会收集我的输入数据吗？**
本项目采用 MIT 开源协议，永久免费开源。软件没有任何账号系统、遥测统计或自建后端，你的所有输入与配置只留在本地电脑中。

## 工作原理与项目结构（给开发者）

```mermaid
flowchart LR
    U["用户输入数字或算式"] --> E["expr.rs 四则表达式解析"]
    E --> A["app.rs 以 USD 为基准换算全部币种"]
    S["storage.rs 便携目录 / LOCALAPPDATA"] <--> A
    R["rates.rs 后台线程 5s 超时双源拉取"] --> A
    R --> P1["主源: open.er-api.com"]
    R -. 失败自动兜底 .-> P2["备源: fawazahmed0/currency-api"]
    W["win_platform.rs 系统主题 / 微软雅黑 / 本地时间"] --> A
```

```text
huilvji/
├── Cargo.toml                  # Rust 包配置与发布优化参数（LTO + strip）
├── Cargo.lock                  # 锁定依赖版本，保证可复现构建
├── build.rs                    # 编译期生成多分辨率 .ico 并嵌入 Windows 资源元数据
├── src/
│   ├── main.rs                 # 窗口初始化与 eframe 原生入口
│   ├── app.rs                  # 主界面、货币卡片、算式结算、搜索添加与快捷键
│   ├── currencies.rs           # 60 种内置货币元数据与基准汇率
│   ├── expr.rs                 # 零依赖递归下降四则表达式解析与数字格式化（含单测）
│   ├── icon.rs                 # 纯 Rust 4x4 超采样矢量图标渲染器（build.rs 与运行时共用）
│   ├── rates.rs                # 后台线程双源免 Key 汇率拉取与兜底逻辑
│   ├── storage.rs              # 便携模式 / LOCALAPPDATA 配置与汇率缓存持久化
│   ├── theme.rs                # 浅色/深色视觉样式与系统中文 UI 字体配置
│   └── win_platform.rs         # Win32 注册表主题检测、本地时间与系统字体加载
├── tools/
│   └── extract_changelog.py    # 发版时从 CHANGELOG.md 自动提取中文 Release 说明
└── .github/workflows/
    ├── build.yml               # push / PR 自动化单测与 Windows 产物构建
    └── release.yml             # 正式发布工作流（打包 huilvji-windows-x64.zip + SHA-256）
```

## 许可协议

本项目基于 [MIT License](LICENSE) 开源。
