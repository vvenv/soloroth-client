# soloroth-ui 技术架构与开发指引

Soloroth 的产品玩家界面：纯 Rust、无 Lua。本 crate 只做「事实快照 → 屏幕四边形 + 命中区 +
输入动作」的纯函数提取；渲染、字体布局、纹理解析、真正的游戏命令执行全部由宿主
（`benilla-app` 的 `native_ui`）完成。

- 定位：`client/crates/soloroth-ui`（benilla 工作区成员，依赖只有 `serde`）
- 宿主：`client/crates/benilla-app/src/native_ui/`（`NativeUiPlugin`）
- 皮肤来源：pfUI Adapta 主题（`src/tokens.rs`）
- 与 stock FrameXML 的关系：世界界面不加载 FrameXML/AddOns，
  选角页 paint 由本 crate 完成、stock GlueXML 画在客户端关掉；FrameXML 回退已移除

## 一、分层架构

```
                 每 帧 (Bevy NativeUiPlugin)
  ┌────────────────────────────────────────────────────────────┐
  │  host: native_ui/snapshot.rs  从 Bevy 资源填充            │
  │          Snapshot（游戏事实：单位/背包/动作条/技能书…）     │
  │                    │                                        │
  │                    ▼                                        │
  │  本 crate: paint(mode, &mut UiState, &Snapshot) -> Frame    │
  │          Frame { quads: Vec<Quad>, hits: Vec<Hit> }         │
  │                    │                                        │
  │                    ▼                                        │
  │  host: ui_pass 转成 UiQuads；Quad.text 由 ui_text 字体     │
  │        atlas 布局；纹理按 Interface\… 路径解析 MPQ          │
  └────────────────────────────────────────────────────────────┘
  输入回程:  鼠标/键盘 → input::hit_test / set_hover / click_snap
            / key_snap → input::Action → native_ui/actions.rs
            执行（发命令、切 wire 槽位、银行/制造操作…）
```

四个关键数据结构，职责严格单向：

| 结构 | 方向 | 内容 |
|---|---|---|
| `snapshot::Snapshot` | host → UI | 每帧游戏事实，纯数据，UI 永不改它（除富 tooltip 填充由 host 完成） |
| `state::UiState` | UI 内部 | 面板开关、tab/滚动、搜索框文本、拖拽、命中焦点等临时状态；部分字段持久化（`LayoutStore`） |
| `quad::Frame` | UI → host | 一帧的绘制四边形 + 可点击命中区 |
| `input::Action` | UI → host | 点击/按键后的语义动作，由宿主翻译成游戏命令 |

绘制模型是**即时模式**：每帧从零重画（`UiState` 里的 rect 类字段每帧在 paint 中重新盖章，
如 `ime_anchor`、`minimap_rect`、`panel_seats`、`drag_bars`）。

`Mode::Glue`（选角/建角）与 `Mode::World`（HUD + 面板）走不同的 paint 子树，但共用 modal。
paint 顺序即 z 语义（见下文 z 带）。

## 二、模块地图

| 模块 | 行数约 | 职责 |
|---|---|---|
| `lib.rs` | 2000 | `paint()` 顶层入口；hover tooltip 大路由（按 HitId 区间查 Snapshot） |
| `quad.rs` | 420 | `Rect`/`Quad`/`Hit`/`Frame` 绘制原语（fill、textured、backdrop、button…） |
| `tokens.rs` | 235 | pfUI Adapta 颜色/纹理常量（PANEL、HEALTH、BAR_TEX…），改观感先来这里 |
| `chrome.rs` | 550 | 面板共用骨架：标题条、关闭钮、拖拽 seat、内容分带（`PAD`/`after_title`/`body_band`/`footer_band`）、宽度档（`width::{S,M,L,XL,MAP}` / `width::fit`）、翻页器 |
| `state.rs` | 900 | `UiState`、`DragPayload`、`LayoutStore`、`state::id`（核心 HitId 常量表）、z 带常量、`panel_stack`/seat 管理 |
| `snapshot.rs` | 790 | `Snapshot` 及各 `*Snap` 结构（host 填充契约） |
| `input.rs` | 4100 | 指针/键盘路由：`hit_at`/`hit_test`/`set_hover`/`click(_snap)`/`key(_snap)`/wheel、拖拽提升、各类列表 offset/视图过滤、`Action` 枚举 |
| `hud.rs` | 1800 | 世界 HUD：单位框、动作条、光环、minimap、聊天/消息日志、XP 条、施法条、头顶血条 |
| `panels.rs` | 3500 | 经典面板：背包、银行、角色、技能书、天赋、地图、任务日志、商人/训练师/ gossip/战利品/制造、设置、键位 |
| `features.rs` | 1700 | Soloroth 特有面板：机器人、挂机、副本、成就、GM |
| `modal.rs` | 150 | 确认/状态对话框（Adapta 模态） |
| `glue.rs` | 625 | 选角/建角（复用 stock CharacterCreate 图集 + Glue 箭头 chrome，中心留给 host 的 3D ModelFFX） |
| `product/` | — | 单人产品目录：副本坐标、传送点（`tele.bin`）、物品搜索（`items.bin`）、Atlas 地图/掉落、成就数据（`achievements_data.rs`）；`product::hit` 是产品行的 HitId 区间（2000+，避开 `state::id`） |
| `bag_sort.rs` | 320 | 背包/银行整理方案（纯逻辑，大量单测） |
| `money.rs` | 200 | 铜分格式化/渲染 |
| `hitmap.rs` | 95 | 命中区量化指纹（0.1px），golden 测试用 |

### host 侧对应物（改接线时看这些）

- `native_ui/mod.rs` — `NativeUiPlugin`：每帧 `native_paint`（填 Snapshot → `paint` → 转 `UiQuads`）、输入事件转发、`NativePaperdoll`/`NativeInspect`（角色 3D 预览画室，无 FrameXML PlayerModel）
- `native_ui/snapshot.rs` — `SnapSources`：从 Bevy 资源填充 `Snapshot`
- `native_ui/actions.rs` — 把 `input::Action` 翻成游戏命令
- `native_ui/{layout,tele,items}_prefs.rs` — `UiState` 子集落盘（面板位置、传送/物品收藏与过滤）
- `ui_pass.rs` / `ui_text.rs` — 四边形绘制、字体 atlas 与文本布局（`TextRun` 由 host 排字）
- `cursor.rs` — 拖拽光标、命中 hover

## 三、HitId 与 z 带

**HitId**（`quad::HitId(u32)`）是点击路由的稳定标识：

- 核心 id 在 `state::id`（`ESC_*`=1…、`ACTION_BASE`=100、`BAG_BASE`=200、`MERCHANT_BASE`=400、`GLUE_*`=700…、`AURA_BASE`=1200、`CRAFT_ROW_BASE`=3128…）
- 产品面板行在 `product::hit`（`BOTS`=2000 … `SPELL_CAST`=3000），新增时避开两表的既有区间
- 区间型 id（`XXX_BASE + i`）配合 `input` 里的 offset 函数换算「可见行 → 数据下标」
- 新增可点控件三件事：定 id 常量 → paint 里 `frame.button(id, …)`（或手动 push `Hit`）→ `input::click` 加分支返回 `Action`；tooltip 要 hover 则在 `lib.rs::hover_tooltip` 加区间

**z 带**（`state.rs`，命中与绘制共享）：

```
面板主体:   PANEL_Z_BASE(150) + rank * PANEL_Z_STEP(50)   // panel_stack 决定叠放次序
施法条:     Z_CAST       = 7900
模态框:     Z_MODAL      = 7950   // 确认/胶水状态/死亡释放，盖在所有面板与施法条之上
弹层/菜单:  Z_POPUP      = 8000
tooltip:    Z_TOOLTIP    = 8100   // tip/popup z 带位于 panels+modal 之上
拖拽残影:   Z_DRAG_GHOST = 8200
```

面板 z 由 `sync_panel_stack`（每帧 World paint 开头）按点击置顶（`raise_panel_at`）动态重排；
`panel_seats` 记录每个面板当帧的 rect + z，供命中换算（共享 id 如 `PANEL_CLOSE` 只有落在
seat 内的那一个才高亮）。

## 四、绘制约定

- 坐标：窗口逻辑像素、y 向下；`Rect::contains` 半开区间
- 观感：颜色一律取 `tokens` 常量，别散落魔法数；贴图走 `Interface\…` 路径（stock MPQ 或
  `Data/patch-M.MPQ`，如 `Interface\AddOns\soloroth\img\bar`），host 负责解析
- 面板骨架：标题条（`TITLE_H` 28）→ 可选 tabs/工具行（`TOOL_H` 22）→ body → footer
  （`FOOTER_H` 20）；横向 inset 与纵向带间距统一 `PAD`（12），控件内部才用 `GAP_TIGHT`（4）。
  **不要在面板里另写一套 `r.x + 12` / 浮动顶栏钮**（这是根目录 AGENTS.md 的硬要求）
- 宽度取 `chrome::width::{S,M,L,XL}`（360/420/480/560）就近档；格子类（背包/银行/天赋）用
  `width::fit(内容)`；地图单独 `MAP`
- 外壳用 `frame.backdrop`（边框在内容外侧，pfUI CreateBackdrop 语义）；`border_box` 则边框
  在内。阴影只画 `backdrop_shadow` 的 3px 环，勿整面拉伸 glow
- 文本：`frame.label` / `label_outlined`（pfUI OUTLINE），对齐用 `Align`，实际字形布局在 host
- 输入法锚点：聚焦的编辑框在 paint 中盖章 `state.ime_anchor = Some(rect)`，host 据此摆 IME

## 五、输入与交互

- host 每帧：`input::set_hover(state, frame, x, y)`（同时记 `state.hover` 供 tooltip / hover
  高亮）→ 点击时 `input::hit_test` 取 id → `input::click_snap(state, id, snap)` → `Action`；
  键盘走 `input::key(_snap)`（面板快捷键 B/C/P/N/M/Y/J/U/I…与命令条一致）
- 列表翻页：`*_list_offset` / `page_max_offset` 系列负责「可视行 ↔ 数据行」；新增带滚动的
  面板照抄该模式（offset 存 `UiState`，wheel 走 `try_native_wheel`）
- 拖拽：左键按下先挂 `ContentDrag`（bag/bank/bag-face/spell/equip/action 载荷），移动过阈值
  才激活；松手未激活则回落为 `source_hit` 的点击。拖拽残影由 `hud::paint_drag_ghost` 画
- 快捷键的「名字 + 默认键」tooltip 文案要和 `input::key` / host 转发一致

## 六、数据与美术资产

| 资产 | 来源 | 备注 |
|---|---|---|
| `data/tele.bin` | `tools/tele/bake-tele-bin.py`（game_tele + locales_area） | 改后需重编客户端 |
| `data/items.bin` | `tools/items/*.py`（旧 Items 插件数据 + item_template 图标） | 同上 |
| `src/product/achievements_data.rs` | `tools/achievements/bake-client-data.py` | 服务器侧用 `gen-achievements.py` 生成迁移 |
| `media/img/*.tga` | bar / glow2 贴图 | `tools/macos/build-product-media.py` 打进 `Data/patch-M.MPQ`（含 Atlas 平面图），源变才重写 |
| stock 图集 | CharacterCreate / TargetingFrame 等 | 只从 MPQ patch 链读，**绝不落 loose 文件** |

`play.sh` / `start-client.sh` 每次启动跑 `install_product_ui`：重打 patch-M，再
`prune-legacy-ui.sh` 清残留 `patch-S` / loose AddOns。改 `soloroth-ui` 源码需要重编客户端
才进游戏；改贴图源后下次启动自动重打 patch-M。

## 七、开发工作流

### 类型检查 / 编译（勿冷编 `client/target`）

```sh
cd client
CARGO_TARGET_DIR=<repo>/release/build/macos/client-target cargo check -p soloroth-ui
# 有 sccache 时加 RUSTC_WRAPPER=sccache（脚本已自动设）
```

日常迭代产物用 `./do.sh build iter`（根目录，`--profile dev`）；改 host / native_ui 接线用
`cargo check --profile play -p benilla-app`（同一 `CARGO_TARGET_DIR` 共享缓存）。UI-only 改动
先 `-p soloroth-ui`，不要拖着 `benilla-app`。

### 测试分层（DEVELOP.md「产品 UI 质量门禁」）

| 层 | 抓什么 | 跑法 |
|---|---|---|
| A 单元 | 逻辑/几何：缺 hit、点错 Action、控件飞出屏幕 | `cargo test -p soloroth-ui`（含各模块 `#[test]`：bag_sort 8、input 39、lib 38 …） |
| B hit-map golden | 布局漂移（位置/尺寸/z） | 同上；golden 在 `tests/goldens/*.json`（world/items/tele/bags/dungeon @1280x800） |
| C 真机接线 | 单测绿但进世界空白 | `tools/macos/ui-smoke.sh`（需本机服务器 + 窗口，账号用 `client/.probe-identity`） |
| D 人工 | 观感/文案/色 | 截图核对 |

有意改可点布局后重写 golden：

```sh
cd client
SOLOROTH_UI_UPDATE_GOLDEN=1 cargo test -p soloroth-ui --test hitmap_golden
```

### 真机探针

- 账号：**绝不**用 `benilla-config/login.env`（玩家的 PLAYER 账号，登录会踢人）；
  用 `client/.probe-identity`（SQUADTEST）
- 环境变量：`WOW_USER/WOW_PASS/WOW_CHAR`、`BENILLA_HOME=/tmp/soloprobe`、
  `WOW_PROBE_LUA(+_AT)`、`WOW_LIVE_SHOT(+_AT)`、`WOW_PROBE_GLUE_LUA/_GLUE_SHOT`、
  `WOW_PROBE_EXIT_AT`、`WOW_WIN=1600x960`；截图落 `$BENILLA_HOME/Screenshots`
- 判断 UI 改动靠截图，不靠推理锚点；pcall 里的错误进聊天框不进日志，未捕获的才记
  `runtime error`

### 新增一个面板的检查单

1. `UiState` 加 `*_open` + 相关 offset/焦点字段；`id`（或 `product::hit`）加区间常量
2. 命令条 / `input::key` 加开关快捷键与 tooltip 文案
3. `chrome` 骨架 + `width` 档写 paint（`panels.rs` 经典类 / `features.rs` 产品类）；
   需要 3D 模型（纸娃娃）时由 host 提供 booth，crate 只留位
4. `input::click` 加分支产出 `Action`；host `native_ui/actions.rs` 实现执行
5. 需要持久化（座位/收藏）→ host `*_prefs.rs`
6. `cargo test -p soloroth-ui`；golden 变更有意则重写；`ui-smoke.sh` 过一遍；截图核对

## 八、边界与红线

- **无 Lua**：本 crate 不 import 任何 Lua 运行时；行为用 Rust 表达
- benilla 自身的 UI 层「不生长」（`benilla-ui` 新文件会挂测试）：产品 UI 扩展写在
  `soloroth-ui` + `benilla-app/native_ui`，不往 benilla 的 FrameXML/Lua 层加东西
- GlueXML / FrameXML 只从 MPQ patch 链读，永不落 loose 文件；无 `patch-S`
- 注释写 1.12 事实或代码表达不了的约束，一两行，随周边风格；中文文案直接内联在 paint 里
- 玩家可见行为变化要同步根目录 `README.md` / `GUIDE.md`（详细真相在 GUIDE）
