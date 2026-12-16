# slot 中文本地化（zh）改动说明

目标：把 slot v1.16.0 的设备端界面（chrome + 设置菜单）改成中文，默认中文，可切回英文，
不改动上游任何持久化 key 的语义。

分支基于上游 tag `v1.16.0`（commit `8fbc608`）。

---

## 1. 改了哪些文件

### 新增

| 文件 | 作用 |
| --- | --- |
| `crates/slot-ui/src/font.rs` | 统一的字形入口：先查 `label.ttf`，没有就回落 Noto Sans SC 子集。`rasterize` / `metrics` / `advance` / `glyph` / `has_glyph` / `rasterize_in` / `rasterize_index` / `rasterize_in_or_cjk`。 |
| `crates/slot-ui/src/i18n.rs` | 轻量 i18n：`t("Settings") -> "设置"`、`sentence("Add {}", n)`、`set_language` / `language`。英文原文即 key，缺失的 key 回落英文（永远不会空白）。 |
| `crates/slot-ui/assets/NotoSansSC-Subset.ttf` | Noto Sans SC wght=400 子集，**2,207,300 字节**，7,653 个字形（GB2312 全集 + 假名 + 符号）。 |
| `crates/slot-ui/assets/NotoSansSC-Subset.ttf.OFL.txt` | SIL OFL 1.1 原文 + 来源/子集化说明（照上游 `label.ttf.OFL.txt` 惯例并排）。 |
| `crates/slot-ui/tests/zh_font.rs` | 豆腐块闸：`QuickRow` / `QuickValue` / `Toast` 里出现的每个字符都必须在两套字体里有字形；**另有真实中文 ROM 标题用例**（走 `text::fit` 断行 + 出墨、以及手写体 `Hand::shape/coverage` 的 fallback）；另测中文标签能出墨且不超过面板宽。 |

### 修改

| 文件 | 改了什么 |
| --- | --- |
| `crates/slot-store/src/slot_state.rs` | 新增 `Language { Zh, En }`（`key()`/`parse()`/`other()`），`SlotState.language` 字段，`Default = Zh`，`parse()` 里 `"language" => …`，`write_slot_state()` 里 `language=zh`。**没有加版本号、没动任何已有 key 的顺序语义**，未知 key 依旧静默忽略。 |
| `crates/slot-store/src/lib.rs` | 导出 `Language`。 |
| `crates/slot-ui/src/lib.rs` | 注册 `pub mod font` / `pub mod i18n`，导出 `t`/`sentence`/`set_language`/`language`/`Language`。 |
| `crates/slot-ui/src/text.rs` | `label_font()` 改走 `font::primary()`；`coverage_from` 用 `font::rasterize`；`line_width` 用 `font::advance`（保证"量宽度"和"画字形"是同一套 fallback 逻辑）；`wrap`/`break_word` 重写支持 CJK 逐字断行 + 禁则；新增 `is_cjk`/`has_cjk` 与 5 个测试。 |
| `crates/slot-ui/src/quick_menu.rs` | `QuickRow::label()`、`QuickValue::text()`、全部图例词（Back/Open/Change/…）、指针/描述文案走 `t()`；新增 `QuickRow::Language`（System 页）与 `QuickValue::Chinese/English`。`ALL` 135→136、`QuickValue::ALL` 57→59、`SYSTEM` 7→8。 |
| `crates/slot-ui/src/toast.rs` | `fixed_text()` / `detail()` 全部走 `t()`；"Same as {}" / "Same as Console {}" 走 `sentence()`。 |
| `crates/slot-ui/src/plate.rs` | `hint_row` / `hint_width` / `hint_coloured` / `pad_hint_width` / `pad_hint_face` 内部对 label 做 `t()`（幂等），所以 `polaroids::LEGEND`、`SHOT_HINTS`、`GUIDE_HINTS` 这些常量表自动中文化，且测量与绘制一致。 |
| `crates/slot-ui/src/keyboard.rs` | 图例与帮助标题走 `t()`；输入框字符步进改 `font::advance`（中文昵称宽度才对）。屏幕键盘的键帽刻字（Space/Shift/Done）保持英文，见"已知问题"。 |
| `crates/slot-ui/src/guide.rs` | 帮助行文案走 `t()`；mono 字体缺字时回落 CJK（`rasterize_in_or_cjk`）。 |
| `crates/slot-ui/src/clock.rs` | `ClockRow::label()` 与 On/Off、12-Hour/24-Hour 走 `t()`。 |
| `crates/slot-ui/src/hand.rs` | **手写体路径接 fallback**：`Placed` 增加 `ch: Option<char>`；`place()` 里 `glyph_id == 0`（手写体没有该字）时按字符走 CJK 字体并用它的 advance 前进；两处 `rasterize_indexed(g.glyph)` 改为"有 `ch` 就用 `font::rasterize(ch)`，否则 `font::rasterize_index(&self.raster, g.glyph)`"。 |
| `crates/slot-ui/src/icon.rs`, `network_menu.rs` | 图标字体路径改走 `font::rasterize_in(font, ch, px)`（符号字体不参与 CJK 回落，但所有 rasterize 调用都收口到 `font` 模块）。 |
| `crates/slot-ui/src/receipt.rs` | 小票文字改走 `font::rasterize`。 |
| `crates/slot/src/app.rs` | `App.language()` / `set_language()` / `take_text_dirty()`；`set_language` 立即设置全局语言、持久化并请求重建文字贴图；`change_setting` 处理 `QuickRow::Language`；`row_value` 返回 `Chinese/English`；启动与 `boot()` 时按 `slot.state` 设置全局语言；键盘标题 "Nickname"/"Server"/"Port" 走 `t()`。 |
| `crates/slot/src/frontend.rs` | 关机菜单（正在重启/正在关机/正在修复）、各类确认对话框、两条按键说明、`Linked`、`Set the clock`、`Caching New Labels`、说明书帮助标题走 `t()`；每帧检查 `take_text_dirty()`，命中就重新 `UiFaces::build()` + `place_ui_faces()` 并重置 `NetworkSync`，实现**运行时切换语言立即生效**（无需重启）。 |

### 测试文件的相应调整（都是"文案变了"的预期调整，不是放宽断言）

- `crates/slot-ui/tests/quick_menu.rs`：英文断言前加 `english()` 取全局语言锁并显式设英文；`QuickValue::ALL` 期望值补 `中文`/`English`；`SYSTEM` 期望值补 `Language`；新增 `the_same_menu_reads_in_chinese` 断言中文标签/取值。
- `crates/slot-ui/tests/toast.rs`：全部用例显式设英文（这些用例钉的是英文文案和它撑出来的尺寸），并加语言锁。
- `crates/slot-ui/tests/guide.rs`：期望值改成 `slot_ui::t("Close")` 等，不再硬编码英文。
- `crates/slot/tests/{bindings,clock,quick_menu}.rs`：少数断言英文文案的地方改成 `slot_ui::t(...)` / `slot_ui::sentence(...)`。

---

## 2. 字体

- 来源：Google Fonts 官方仓库
  `https://github.com/google/fonts/raw/main/ofl/notosanssc/NotoSansSC%5Bwght%5D.ttf`（变量字体，`fvar` 默认 `wght=100`，直接给 fontdue 用会渲染成极细体，所以先实例化到 400）。
- 许可证：SIL Open Font License 1.1（`crates/slot-ui/assets/NotoSansSC-Subset.ttf.OFL.txt`）。
  子集属于 OFL 下的 Modified Version，仍按 OFL 分发。
- 子集化命令（fonttools 6.x，`pyftsubset` 在 `~/.local/bin`）：

```bash
# 1) 变量字体 -> 静态 Regular
python3 - <<'PY'
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
f = TTFont('NotoSansSC[wght].ttf')
instantiateVariableFont(f, {'wght': 400}, updateFontNames=True).save('noto-400.ttf')
PY

# 2) 收集字符集：GB2312 全集 + ASCII/Latin-1 + CJK 标点 + 假名 + 常用符号
#    （再加上源码里出现的所有非 ASCII 字符，保证界面文案不漏字）
python3 - <<'PY'
import pathlib
chars = set()
for root in [pathlib.Path('crates'), pathlib.Path('web/src')]:
    for p in root.rglob('*'):
        if p.is_file() and p.suffix.lower() in ('.rs','.ts','.tsx','.css','.html','.json','.md','.toml','.yaml','.yml','.sh'):
            chars.update(c for c in p.read_text(encoding='utf-8') if ord(c) > 0x7e)
# GB2312 全集：按双字节枚举 A1A1..F7FE 再解码
for hi in range(0xA1, 0xF8):
    for lo in range(0xA1, 0xFF):
        try:
            chars.add(bytes([hi, lo]).decode('gb2312'))
        except UnicodeDecodeError:
            pass
chars.update(chr(c) for c in range(0x20, 0x7F))      # ASCII
chars.update(chr(c) for c in range(0xA0, 0x100))     # Latin-1
chars.update(chr(c) for c in range(0x3041, 0x3097))  # hiragana
chars.update(chr(c) for c in range(0x30A1, 0x3100))  # katakana
chars.update("★☆♪①②③④⑤℃№←↑→↓■□●○◆◇…—·“”‘’（）《》「」『』【】")
chars -= {'\n', '\t'}
pathlib.Path('/tmp/zh-chars.txt').write_text(''.join(sorted(chars)), encoding='utf-8')
PY

# 3) 子集化
pyftsubset noto-400.ttf \
  --text-file=/tmp/zh-chars.txt \
  --layout-features='' --no-hinting --desubroutinize \
  --drop-tables+=DSIG,GSUB,GPOS,GDEF,BASE,STAT,vhea,vmtx \
  --output-file=crates/slot-ui/assets/NotoSansSC-Subset.ttf
```

- 结果：**2,207,300 字节**，7,653 个字形。
- 字符集选择：**GB2312 全集**（6763 汉字 + 682 个符号/标点，共 7445 字），再加 ASCII / Latin-1、
  CJK 标点与全角形式、平假名与片假名（日版卡带标题）、常用符号（★☆♪①②、℃、箭头、几何形状）。
  理由见下面"为什么不是只做一级字库"。
- 验证：`cargo test -p slot-ui --lib font::` 断言 `fontdue::Font::from_bytes` 能读、`rasterize('设', 16.0)` 的 coverage 非空且宽高 > 0、advance 在 12~17px 区间；`tests/zh_font.rs` 断言所有界面字符都有字形（没有豆腐块）。

### 为什么是 GB2312 全集而不是一级字库

- 一级字库（3755 字）子集 **1,109,720 字节**；全集（6763 字）**2,207,300 字节**，差 1.1 MB。
- 这台掌机的 ROM 名是中文的（`口袋妖怪 漆黑的魅影 5.0EX 内置修改器版.gba` 这种），
  一级字库能覆盖绝大多数，但整合包里混二级字（如「淼」「焱」「璟」）的并不罕见，
  一旦缺字就是整条标题豆腐块。
- 二进制代价：+1.1 MB，相对"游戏列表里随机出现豆腐块"完全不值一提（参考版本是 41 MB）。
- 仍然**不覆盖** GBK/GB18030 独有字（例如「翀」，不在 GB2312 里）。中文 ROM 名里出现这类字的
  概率远低于二级字；要彻底消灭得做 GBK 子集（约 2 万字 / 数 MB），这轮没做。

### 改字体后必须重跑子集

新增中文文案 = 新增字符，字符不在子集里就是豆腐块。改了任意中文文案后重跑上面第 2、3 步，然后 `cargo test -p slot-ui --test zh_font` —— 它会指名哪个字符缺字形。

---

## 3. i18n 调用范式

```rust
use crate::i18n::{sentence, t};

// 1) 直接把英文原文当 key
pub fn label(self) -> &'static str { t("Brightness") }        // 亮度

// 2) 带数字/变量的句子
format!("{}", sentence("Add {}", &n.to_string()))             // 添加 3

// 3) 运行时拼的 label（&str，不必是 'static）
let w = hint_width(key, t(label));

// 4) 语言菜单专用：语言名用自己的文字写
crate::i18n::language_name(crate::i18n::Language::Zh)          // 中文
```

- `t()` 接收任意 `&str` 并返回同生命周期，所以既能在返回 `&'static str` 的函数里用，也能用在运行时字符串上。
- **`t()` 是幂等的**：对已经翻好的中文再 `t()` 一次不会变。`plate.rs` 的宽度计算和绘制都调 `t()`，靠的就是这点。
- 新增一条翻译 = 在 `i18n.rs` 的 `zh()`（或 `zh_template()`）里加一行，然后把调用点包成 `t("...")`。不需要注册、不需要改签名。
- 缺翻译时回落英文，不会出现空白脸。

### 已知英文原文与枚举名不一致的地方

按屏幕实际文字翻，不看枚举名：

| 枚举 | 屏幕英文 | 中文 |
| --- | --- | --- |
| `QuickRow::General` | Shelf | 书架 |
| `QuickRow::Game` | Gameplay | 游戏 |
| `QuickRow::Network` | Tools | 工具 |
| `QuickRow::Wifi` | Wi-Fi | Wi-Fi（不翻） |
| `QuickRow::Server` | Gamebit | Gamebit（产品名，不翻） |
| `Controls` | Controls | 按键 |

---

## 4. 编译与测试结果

### `cargo check --workspace`

**通过**（0 error；仅剩上游原有的 `slot-gfx/src/kms.rs` deprecation warning，与本次改动无关）。

### `cargo test -p slot-ui`

**全部通过**（含新增的 `font`/`text`/`i18n`/`zh_font` 用例，以及按上面第 1 节调整过断言的 `quick_menu`/`toast`/`guide` 用例）。

### `cargo test -p slot --test <每个目标>`（逐个 target 跑，Linux）

通过的略。**未通过的分两类：**

**(a) 与本次改动无关、Linux 上本来就跑不了（上游问题）**

| target | 原因 |
| --- | --- |
| `render_studio` | `use slot_gfx::HeadlessSurface`，该符号 `#[cfg(target_os = "macos")]`，文件本身没加 macos gate → Linux 编译失败。 |
| `render_fetch_art` | 同上。 |
| `romm_ui` | `requires the features: romm`，需要 `--features romm`。 |

其余 21 个 `render_*.rs` 都自带 `#![cfg(target_os = "macos")]`，在 Linux 上编成空 crate，等于没跑（快照测试只能在 macOS 上跑）。

**(b) 与文案无关，且在干净的 v1.16.0 上同样失败（已做基线对照）**

| target | 现象 | 基线（v1.16.0 原样） |
| --- | --- | --- |
| `header_index_boot` | `boot_drops_index_entries_for_games_no_longer_on_the_card`：`peek_gb_header` 对已删卡带仍返回 Some。纯文件索引逻辑，不经过任何 UI 文案。 | **同样失败**（`assertion failed: peek_gb_header(&rom).is_some()`，1 passed / 1 failed） |
| `nds_emu` | `stepping_ahead_overlaps_the_core_with_the_caller`：`step_ahead waited 4.36ms a frame`，阈值 4ms。测的是线程调度，机器慢一点就挂。 | **同样失败**（4.36ms > 4ms，4 passed / 1 failed） |

> 基线做法：`git worktree add /home/lsl/Projects/slot-base HEAD`（即未改动的 v1.16.0），
> 独立 `CARGO_TARGET_DIR` 跑同样的 target。所以这两条是**上游在本机的既有问题**，不是本次改动引入的。

**(c) 因文案变化而"预期失败"的测试**

没有留下失败的。原本会因为中文而挂的用例（`quick_menu` / `toast` / `guide` / `bindings` / `clock` / `update_ui` 里断言英文文案或依赖 `About` 是 System 页最后一行的那些）都已改成"显式设定语言后再断言"，或改成用 `slot_ui::t(...)` 表达期望值。也就是说：**渲染出来的像素没有被断言为空或溢出**，只是断言方式改成语言中立了。

---

## 5. 体积

| 项 | 字节数 |
| --- | --- |
| Noto Sans SC 变量字体原文件 | 17,772,300 |
| 实例化到 wght=400 | 10,595,932 |
| 一级字库（3755 字）子集（未采用） | 1,109,720 |
| **子集（入库的那个，GB2312 全集）** | **2,207,300** |
| `slot` 二进制（device profile, x86_64 本机） | 20,106,056 |
| 同上，未改动的 v1.16.0 基线 | 17,871,592 |
| **二进制增量** | **+2,234,464（+12.5%）** |

> 上游 aarch64 CI 产物是 16,991,640 字节；本机只能编 x86_64，所以给了同机同 profile 的
> 基线差值作对照——增量基本等于字体本体 2.2 MB 加少量 Rust 侧代码和元数据。

字体加载开销（release，一次性）：

| 项 | 耗时 |
| --- | --- |
| `font::cjk()` 首次 `Font::from_bytes`（含建 cmap） | 107 ms |
| 首个汉字 `rasterize`（冷） | 7.2 ms |

启动时文字贴图在 `slot-ui-faces` 工作线程上构建，这段开销与开机其它工作重叠；运行时切语言
会同步重建一次，有一次性 ~0.1 s 的顿挫（可接受，且只发生在用户主动改语言时）。

## 6. 排版验证数据

字体：Noto Sans SC Regular 子集。追踪 `tracking = round(px * 0.10)`，与上游一致。

13 字中文标签 `插卡后自动继续上次的游戏进度`，`fit_box(max_h=480, max_lines=2, px=20)`：

| 面板宽 | max_w | 结果 | 最宽行 |
| --- | --- | --- | --- |
| 640×480 | 576.0 | 1 行 | 306.0 px |
| 720×480 | 656.0 | 1 行 | 306.0 px |
| 264（压测窄框） | 200.0 | 2 行：`插卡后自动继续上次` / `的游戏进度` | 196.0 px |

- 单字 advance ≈ 20.99 px（px=20 时），即中文按方块字正常推进，不会算成 0 宽也不会撑双倍。
- 断行后每行 `line_width <= max_w` 是断言过的（`text::tests::chinese_wraps_inside_the_box`）。
- 禁则：`，。、：；！？）》」』】` 不会出现在行首，`（《「『【` 不会出现在行尾（`punctuation_does_not_start_a_line`）。
- 菜单一级标签（px=30）最长的是「开机自动继续」6 字 ≈ 190 px，远小于 480 可用宽；`quick_label_face` 的面宽断言 ≤ `OUT_W`。

---

## 7. 已知问题 / 没做完的部分（诚实清单）

1. **web 管理界面仍是英文**（`web/src/i18n/` 只有 en bundle，`web/public/fonts/label.ttf` 没换）。
   本次只做设备端。web 保持英文，所以不存在豆腐块问题；release notes 应写明。
2. **子集覆盖 GB2312 全集，但不覆盖 GBK/GB18030 独有字**（例如「翀」「锟」这类）。
   中文 ROM 标题、收藏夹名、说明书正文里如果出现 GB2312 之外的字，仍然是豆腐块。
   要彻底消灭得做 GBK 子集（约 2 万字，数 MB），这轮没做。
   `hand.rs` 的手写体路径已经接上 fallback，所以 GB2312 内的中文卡带标题（走手写体渲染的）
   也能正常显示——`tests/zh_font.rs` 里有真实标题的用例。
3. **说明书（guide）正文**：mono 字体缺字时会回落 Noto，但列宽/换行是按 mono 的等宽字符算的
   （`cell()` 用 `'M'` 的 advance），中日韩宽字符会让该行实际宽度超出列数，右端可能被裁。
   UI 文案（帮助行、标题）已中文，正文排版没有做 CJK 感知。中文说明书建议关掉 wrap 用平移看。
4. **设备上没有中文输入入口**（已核对）：`keyboard::Layout` 只有 `General`/`Host`/`Numeric` 三种
   ASCII 布局，`KeyboardFor` 的 5 个用途（密码、收藏夹名、网络名、RomM 服务器/端口、昵称）都走它们，
   所以昵称只能是拼音/英文，不会出现"中文昵称豆腐块"。
   **但**收藏夹名/ROM 文件名是另一回事：`name_ok()` 允许任意 UTF-8，网页端或直接从卡上来的
   `Config/collections/*.txt` 里可以出现中文名，ROM 文件名更是中文——这些走 `text::fit` +
   `hand.rs` 的 fallback，GB2312 内的字现在都能正常显示（`tests/zh_font.rs` 有真实标题用例）。
   屏幕键盘键帽字样（Space / Shift / Delete / Done）保持英文。
5. **日期显示**：`ClockRow::Date` 的值仍是 `SEP 15 2026` 这种英文月份缩写；
   `date_time_text`（跑马灯时钟）同理。行标签「日期/时间/城市/时钟」已中文，值没重构。
6. **运行时切换语言的重建范围**：`UiFaces`（菜单标签/取值/图例/toast/对话框）与 `NetworkSync` 会重建；
   `ClockFaces`、`NetworkSync` 之外的少量缓存面（如已打开的时钟屏、正在显示的更新提示）要重新进页面才刷新。
   换语言后会立即看到设置菜单变中文，属于可用范围。
7. **`crates/slot/examples/record.rs` 在 Linux 上编不过**（同样因为 `HeadlessSurface`），上游问题，未改。
8. `header_index_boot` / `nds_emu` 两个 target 的失败已在干净的 v1.16.0 上复现，属上游既有问题（见第 4 节 (b)）。

---

## 8. 复现命令

```bash
cargo check --workspace
cargo test -p slot-ui
cargo test -p slot-ui --test zh_font          # 豆腐块闸
cargo build --profile device -p slot --no-default-features --features device
```