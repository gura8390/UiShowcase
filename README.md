# 澄明界面展示（UiShowcase）

基于 **Rust + `egui`（`eframe` + OpenGL `glow` 后端 + `AccessKit` 无障碍桥接）** 构建的 Windows 桌面 UI 设计规范交互展示应用，配套工程设计规范 [设计规范草案_澄明原生工具风.md](./设计规范草案_澄明原生工具风.md)。

当前为 **`main` 稳定线路 `0.0.4-p2`**（原 `preview/预览版` 已合并），相对 `0.0.2-p3` 的主要变化：

- **Win10 式 0px 纯直角方块**：窗口、卡片、按钮、输入框、下拉弹层、开关、滑块、徽章与弹窗全部取消圆角；
- **澄明升级色板**：浅色画布 `#EEF1F6` / 深色画布 `#0F141B`，默认强调蓝 `#1F6FEB` / `#5EA6F8`，中性色与边框按冷瓷灰重新推导；
- **收紧的双密度尺寸**：标准密度控件高 `34 pt`、导航项 `36 pt`，紧凑密度 `28 pt` / `30 pt`；
- **规范文档改用 `DESIGN.md` 范式**：YAML 令牌区 + Overview / Colors / Typography / Layout / Elevation & Depth / Shapes / Components / Motion / Do's & Don'ts（结构参考 [VoltAgent/awesome-design-md](https://github.com/VoltAgent/awesome-design-md)）。
- **规范补充**：视觉居中与对齐判定、设置表单行防溢出、同组控件样式一致、状态文案最小化与反馈去重、空状态纯净、大型结果集渲染边界，以及参考应用参数的移植边界。
- **P2 修订（`0.0.4-p2`）**：设置表单右侧控件列改为统一列宽 + 左对齐基准线（禁止列内居中排成锯齿状）；新增同一视图/弹窗禁止重复等价动作按钮硬规，即时生效型设置窗移除冗余底栏「关闭设置」仅保留右上角唯一「关闭」。
- **P1 新功能（`0.0.4-p1`）**：
  - 新增「统计图」页：折线图 / 条形图、固定六色 `chart_series` 系列色板、悬停提示、图例开关与键盘遍历、空 / 错误状态、数据表回退；
- 按钮只保留动作按钮 / 图标按钮 / 其他控件三类，移除幽灵按钮；动作按钮包含独立动作按钮与分段选择各段，同排按最长标签共享宽度；分段选择尽量改用下拉，超宽时弃用分段；
  - 侧栏默认完整展示，完整模式固定 192 pt、缩略模式 84 pt、窗口宽 < 980 pt 自动折叠；设置内新增「启动时侧栏：完整展示 / 缩略显示」并持久化；
  - 补标准 MCP 本地 HTTP 服务（默认 `127.0.0.1:48731`），可通过 MCP 读写状态、切页、改设置、控制图表演示与窗口；
  - 按钮分类、现代下拉 / 滑块强制复用、已规范组件强制绑定、设置弹窗滚动槽与固定底栏等规范条款已写入 P1 草案待审稿。

---

## 核心特性

- **可调侧栏与纯净窗口骨架**
  - 左侧导航分栏仅承载 4 个内容页面切换；默认完整展示（完整模式固定 192 pt，`76..=280 pt` 可拖动），也可在设置里选择「缩略显示」（84 pt）并持久化；窗口宽 `< 980 pt` 或宽度不足以容纳完整标题时自动切换居中紧凑简称（保留完整 AccessKit 名称与悬停提示）；
  - 右上角固定放置 **「设置」** 与 **「关于」** 入口，外观/字体/主题/强调色/密度统一收归「设置」弹窗管理；
  - 窗口本体仅保留右上角原生关闭键这唯一退出入口，正文下方无低信息含量状态栏。
- **0px 纯直角与语义双主题**
  - 全部容器与控件统一 0px 直角，靠「冷瓷灰画布 + 白色表面 + 1px 细边框」分层，全局关闭阴影；
  - 支持浅色 / 深色 / 跟随 Windows 系统（联动 DWM 深色标题栏）与 4 组品牌强调色（澄明蓝 / 青瓷绿 / 暮山紫 / 琥珀金），以及标准 / 紧凑双密度。
- **两类统一动效标准（尊重系统「减少动画」且零空闲开销）**
  - **切换式动画**：左侧 3px 品牌强调色指示条 `140 ms` 平滑跟滑 + 内容区方向性纵向微滑入（`±14 pt`）与 `150 ms` 淡入；
  - **弹出式动画**：「设置」、「关于」与「二次确认」全部采用统一居中模态弹窗，从主窗口正中央 `0.88 → 1.0` 缓出缩放 + `160 ms` 淡入。
- **高 DPI 锐利文字与双字体实时切换**
  - 通过 `build.rs` 向可执行文件直接嵌入 `PerMonitorV2` 清单（运行时 `GetProcessDpiAwareness == 2`）与多分辨率 `.ico` 应用图标；
  - 基于 OpenGL `glow` 按屏幕真实 `pixels_per_point` 1:1 光栅化字形图集，在 100% / 125% / 150% / 200% 缩放屏显下清晰锐利；
  - 内嵌 `FZGWKaiS.ttf`（方正公文楷体），在「设置」弹窗内支持一键切换「方正公文楷体 / 微软雅黑 UI」。
- **四大内容页 + 两大居中弹窗**
  1. **总览与色板**：等宽等高核心原则卡片、实时响应主题/强调色的语义色板网格、字体层级与等宽数据排版双栏对照；
  2. **统计图**：折线图与条形图、悬停提示、图例开关、键盘遍历、空 / 错误状态、数据表回退与现代系列色板展示；
  3. **典型工具界面**：统一工具栏、非阻塞模拟后台核查进度/取消（空闲态自动留白）、严格四列防重叠核查记录表、贴底对齐详情面板、空状态演示及危险操作居中模态二次确认；
  4. **控件与交互态**：五态按钮（默认/悬停/按下/禁用/键盘焦点）、内联校验错误、自绘现代下拉框、拨动开关、分段选择、现代滑块与等宽等高 2×2 状态反馈四件套；
  5. **主题与设置（居中弹窗）**：浅色 / 深色 / 跟随 Windows 系统、4 组品牌强调色、标准/紧凑双密度、启动时侧栏完整/缩略、关闭隐藏到托盘、基于 Windows 启动文件夹 `.lnk` 快捷方式的开机自启管理（不写注册表）与 JSON 持久化；
  6. **关于与环境（居中弹窗）**：实时读取版本号、渲染后端、当前缩放倍率、`pixels_per_point`、视口逻辑/物理尺寸与系统托盘状态。
- **统一的交互与无障碍规范**
  - **文本可选统一原则**：所有按钮、导航项、分段切换、开关、下拉框、滑动条与可点击列表行禁止拖选复制；其余全部展示性文字均支持鼠标拖选与 `Ctrl+C` 复制，选区配色满足高对比度；
  - **全量 AccessKit -> Windows UI Automation 支持**：全部自绘控件显式注册中文无障碍名称、角色与状态，并配套自动化 UIA、侧栏比例、居中弹窗、`.lnk` 启动项、几何防重叠与最小窗口（`820×540`）回归测试。
- **完整的 Windows 桌面工程闭环**
  - 自定义 `winit` 隐藏窗口事件循环包装器（`src/event_loop.rs`），窗口隐藏到托盘或最小化时零轮询空转且即时响应托盘「退出」「打开主窗口」与单实例唤醒；
  - Win32 原生托盘（`NOTIFYICON_VERSION_4` + `WS_EX_TOPMOST` + `WM_CONTEXTMENU` + KB135788），确保 Windows 11 右键托盘菜单始终位于任务栏前方；
  - 基于命名 `CreateMutexW` 的单实例排他与重复启动自动唤回已有窗口。

---

## 目录结构

```text
UiShowcase/
├── Cargo.toml                         # Rust 工程配置（eframe 0.33 / glow / accesskit / windows）
├── build.rs                           # 编译期嵌入多分辨率应用图标与 PerMonitorV2 清单
├── assets/
│   ├── app.ico                        # 多分辨率应用图标
│   └── fonts/FZGWKaiS.ttf             # 内嵌方正公文楷体
├── src/
│   ├── main.rs                        # 单实例排他入口与窗口启动配置
│   ├── event_loop.rs                  # Windows 隐藏窗口事件循环包装器
│   ├── app.rs                         # 四内容页 + 统一居中弹窗 + 可调侧栏主应用
│   ├── charts.rs                      # 折线图 / 条形图自绘组件、图例、提示与键盘遍历
│   ├── mcp.rs                         # 本地 Streamable HTTP MCP 服务（JSON-RPC 2.0）
│   ├── theme.rs                       # 澄明升级语义色板、四组强调色、双密度与 0px 直角常量
│   ├── widgets.rs                     # 全套直角自绘控件、居中弹窗容器与 AccessKit 语义
│   ├── system.rs                      # Win32 原生托盘、DWM 标题栏、系统主题与启动文件夹 .lnk 自启
│   └── settings.rs                    # 本地 JSON 配置持久化与隔离环境支持
├── Tests/
│   ├── Verify-UiAutomation.ps1        # UI Automation、侧栏、弹窗、.lnk 与托盘回归脚本
│   └── Verify-Mcp.ps1                 # 项目 MCP 工具发现、页面/设置/图表/弹窗/退出回归脚本
└── 设计规范草案_澄明原生工具风.md       # DESIGN.md 范式的规范文档
```

---

## 下载与运行

`main` 稳定线路的构建可前往 [GitHub Releases](https://github.com/gura8390/UiShowcase/releases) 下载单文件 `UiShowcase.exe` 双击运行（无需额外运行库或外部字体安装）；当前版本也可按下方步骤在本地编译运行。

---

## 本地构建与自动化验收

环境要求：Windows 10/11 x64、Rust 1.95+（`x86_64-pc-windows-msvc`）、MSVC C++ Build Tools（包含 `link.exe` 与 Windows SDK）以及系统 `msyh.ttc` 字体。

```powershell
# 在「x64 Native Tools Command Prompt for VS 2022」或已加载 vcvars64.bat 的终端中：
cargo build --release

# 运行 UI Automation、DPI、侧栏、弹窗、.lnk 自启、持久化、单实例与托盘回归测试
powershell -NoProfile -ExecutionPolicy Bypass -File .\Tests\Verify-UiAutomation.ps1

# 通过项目自己的 MCP 运行端到端回归（自动拉起隔离配置的 UiShowcase）
powershell -NoProfile -ExecutionPolicy Bypass -File .\Tests\Verify-Mcp.ps1
```

构建产物位于 `target\release\UiShowcase.exe`。

---

## MCP 接入

- **传输**：本地 Streamable HTTP（MCP JSON-RPC 2.0），仅绑定 `127.0.0.1`。
- **地址**：`http://127.0.0.1:48731/mcp`（可用环境变量 `UISHOWCASE_MCP_PORT` 覆盖端口；被占用时自动尝试后续 9 个端口，实际端口可由 `uishowcase_get_status.mcp_port` 读回）。
- **客户端配置示例**：

```json
{
  "mcpServers": {
    "uishowcase": {
      "type": "http",
      "url": "http://127.0.0.1:48731/mcp"
    }
  }
}
```

- **核心工具**：`uishowcase_get_status`、`uishowcase_list_pages`、`uishowcase_navigate`、`uishowcase_get_settings`、`uishowcase_update_settings`、`uishowcase_set_autostart`、`uishowcase_set_chart_demo`、`uishowcase_open_panel`、`uishowcase_set_window_visible`、`uishowcase_quit`。
- 验收脚本通过 `initialize` → `tools/list` → 页面 / 图表 / 设置调用 → 错误参数反馈 → 重新读回 → `uishowcase_quit` 完成闭环。
