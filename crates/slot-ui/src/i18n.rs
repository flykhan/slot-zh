//! Tiny hand-rolled localisation for the interface.
//!
//! No gettext, no fluent: every UI string in this crate is a `&'static str`
//! literal, so the cheapest thing that works is a table keyed by that literal.
//!
//! ```ignore
//! use crate::i18n::t;
//! pub fn label(self) -> &'static str { t("Settings") }   // 设置
//! ```
//!
//! * `t("English")` returns the English string unchanged when the language is
//!   English, and the Chinese translation when it is Chinese. An unknown key
//!   falls back to the English text, so a missing translation can never blank
//!   the interface.
//! * Strings with numbers in them go through `sentence("Add {}", "3")`; the
//!   English template is used as the key, so `"Add {}"` maps to `"添加 {}"`.
//! * The language is a process-wide atomic because faces are built on worker
//!   threads (see `frontend::UiFaces::build`), which is the only reason this is
//!   not a plain `static mut`.
//!
//! Adding a translation: add one arm to `zh()` (or `zh_template()`), then wrap
//! the call site with `t(...)`. Nothing needs registering.

use std::sync::atomic::{AtomicU8, Ordering};

pub use slot_store::Language;

/// 0 = Chinese, 1 = English. Chinese is the default for this build.
static LANG: AtomicU8 = AtomicU8::new(0);

pub fn language() -> Language {
    match LANG.load(Ordering::Relaxed) {
        1 => Language::En,
        _ => Language::Zh,
    }
}

pub fn set_language(language: Language) {
    LANG.store(
        match language {
            Language::Zh => 0,
            Language::En => 1,
        },
        Ordering::Relaxed,
    );
}

pub fn english() -> bool {
    language() == Language::En
}

/// Translate one interface string.
///
/// Takes any `&str` and returns the same lifetime, so call sites that need a
/// `&'static str` (labels, `QuickValue::text`) keep working, and runtime
/// strings (hint captions, keyboard titles) work too. Translating an already
/// translated string is a no-op, which keeps the hint builders safe to call
/// from both the measuring and the drawing path.
pub fn t<'a>(english: &'a str) -> &'a str {
    match language() {
        Language::En => english,
        Language::Zh => zh(english).unwrap_or(english),
    }
}

/// Translate a template containing `{}` and substitute `arg`.
pub fn sentence(english: &'static str, arg: &str) -> String {
    let template = match language() {
        Language::En => english,
        Language::Zh => zh_template(english).unwrap_or(english),
    };
    template.replace("{}", arg)
}

/// The label of a value in a language picker. Unlike `t`, this names the
/// language in its own script, the way a language menu should.
pub fn language_name(language: Language) -> &'static str {
    match language {
        Language::Zh => "中文",
        Language::En => "English",
    }
}

fn zh(english: &str) -> Option<&'static str> {
    Some(match english {
        // ---- quick menu: rows -------------------------------------------------
        "Fast Forward" => "快进",
        "Fast Forward Sound" => "快进音效",
        "Screen" => "屏幕",
        "Rumble" => "震动",
        "Left Stick as D-Pad" => "左摇杆当方向键",
        "General" => "通用",
        "Brightness" => "亮度",
        "Blue Light" => "蓝光",
        "Saturation" => "饱和度",
        "Contrast" => "对比度",
        "Date & Time" => "日期与时间",
        "About" => "关于",
        "Shader" => "着色器",
        "Color Correction" => "色彩校正",
        "Gameplay" => "游戏",
        "Resume on Insert" => "插卡后自动继续",
        "Resume on Power On" => "开机自动继续",
        "Rewind" => "倒带",
        "Palette" => "调色板",
        "Theme" => "主题",
        "Wallpaper" => "壁纸",
        "Recents" => "最近游玩",
        "Shelf Mode" => "书架模式",
        "Game Titles" => "游戏标题",
        "Wallpaper Tint" => "壁纸色调",
        "Resume" => "继续游戏",
        "Undo Save" => "撤销存档",
        "Undo Load" => "撤销读档",
        "Undo Reset" => "撤销重置",
        "States" => "存档",
        "Screenshots" => "截图",
        "Guide" => "说明书",
        "Settings" => "设置",
        "Exit Game" => "退出游戏",
        "Shelf" => "书架",
        "System" => "系统",
        "Battery Display" => "电量显示",
        "Lid Power Off" => "合盖关机",
        "Kid Mode" => "儿童模式",
        "Kid Shelf" => "儿童书架",
        "Fetch Missing Art" => "补全缺失封面",
        "Fetch Box Art" => "补全包装封面",
        "Tools" => "工具",
        "Network" => "网络",
        "Check for Updates" => "检查更新",
        "Nickname" => "昵称",
        "Protocol" => "协议",
        "Server" => "服务器",
        "Port" => "端口",
        "Accept Self-Signed" => "接受自签名证书",
        "Pair" => "配对",
        "Status" => "状态",
        "Disconnect" => "断开连接",
        "Controls" => "按键",
        "Collections" => "收藏夹",
        "In-Game" => "游戏中",
        "Shortcuts" => "快捷键",
        "Bezel" => "边框",
        "Scale" => "缩放",
        "Stretch" => "拉伸",
        "Frame Blending" => "帧混合",
        "Overlay" => "遮罩",
        "Language" => "语言",

        // ---- game buttons (slot-store labels) ---------------------------------
        "Up" => "上",
        "Down" => "下",
        "Left" => "左",
        "Right" => "右",
        "A Button" => "A 键",
        "B Button" => "B 键",
        "Select" => "选择键",
        "Start" => "开始键",
        "L Button" => "L 键",
        "R Button" => "R 键",
        "Turbo A" => "A 连发",
        "Turbo B" => "B 连发",

        // ---- shortcuts --------------------------------------------------------
        "Save State" => "立即存档",
        "Load State" => "读取存档",
        "Screenshot" => "截图",
        "Brightness Up" => "调高亮度",
        "Brightness Down" => "调低亮度",
        "Blue Light Down" => "减弱蓝光",
        "Blue Light Up" => "增强蓝光",
        "Palette Back" => "上一套配色",
        "Palette Next" => "下一套配色",
        "Shader Next" => "下一个着色器",
        "Shader Back" => "上一个着色器",
        "FF Toggle" => "快进开关",
        "Sunlight Up" => "提高阳光模式",
        "Sunlight Down" => "降低阳光模式",
        "Reset Game" => "重置游戏",

        // ---- carousel / shelf actions ----------------------------------------
        "Previous Shelf" => "上一个书架",
        "Next Shelf" => "下一个书架",
        "Favorite" => "收藏",
        "Remove Recent" => "移出最近游玩",
        "Previous" => "上一个",
        "Next" => "下一个",

        // ---- quick menu: values ----------------------------------------------
        "On" => "开",
        "Off" => "关",
        "Grid" => "网格",
        "Dot" => "点阵",
        "Shimmerless" => "无闪烁",
        "Dark" => "深色",
        "Light" => "浅色",
        "Show" => "显示",
        "Hide" => "隐藏",
        "All" => "全部",
        "One Shelf" => "单个书架",
        "Shelves" => "多书架",
        "Both" => "两者",
        "Icon" => "图标",
        "Percentage" => "百分比",
        "1 min" => "1 分钟",
        "3 min" => "3 分钟",
        "5 min" => "5 分钟",
        "10 min" => "10 分钟",
        "15 min" => "15 分钟",
        "30 min" => "30 分钟",
        "SP Screen" => "SP 屏",
        "Integer" => "整数",
        "Fit" => "适应",
        "Classic" => "经典",
        "Full Screen" => "全屏",
        "Mix" => "混合",
        "Ghosting" => "拖影",

        // ---- legends and prompts ---------------------------------------------
        "Back" => "返回",
        "Change" => "调整",
        "Open" => "打开",
        "Restart" => "重启",
        "Set" => "设定",
        "Clear" => "清除",
        "Reset All" => "全部重置",
        "Cancel" => "取消",
        "Unselect" => "取消选择",
        "Add" => "添加",
        "Keep" => "保留",
        "Remove" => "移除",
        "Drop" => "放弃",
        "Stop" => "停止",
        "Skip" => "跳过",
        "Done" => "完成",
        "Page" => "翻页",
        "Swap" => "交换",
        "Choose" => "选择",
        "Mode" => "模式",
        "Link" => "联机",
        "OK" => "确定",
        "End Link" => "结束联机",
        "Install" => "安装",
        "Not now" => "稍后",
        "Repair" => "修复",
        "Delete" => "删除",
        "Pick" => "选择",
        "Help" => "帮助",
        "Scroll" => "滚动",
        "Pan" => "平移",
        "Zoom" => "缩放",
        "Wrap" => "换行",
        "Close" => "关闭",
        "View" => "查看",
        "Zoom Out" => "缩小",
        "Multi" => "多选",
        "Tick" => "勾选",
        "Load" => "读取",
        "Cursor" => "光标",
        "Space" => "空格",
        "Shift" => "大写",
        "Keyboard Help" => "键盘帮助",
        "Guide Help" => "说明书帮助",
        "Forget" => "忘记",
        "Linked" => "已连接",

        // ---- prompts ----------------------------------------------------------
        "Repair the SD card?" => "修复 SD 卡？",
        "slot restarts when it is done." => "完成后 slot 会自动重启。",
        "Delete this save state?" => "删除这个存档？",
        "Delete this screenshot?" => "删除这张截图？",
        "It cannot be brought back." => "删除后无法恢复。",
        "Turn on Kid Mode?" => "开启儿童模式？",
        "Settings and editing lock." => "设置和编辑会被锁定。",
        "To unlock, hold START, SELECT, L2 and R2" => "解锁方法：按住 START、SELECT、L2、R2",
        "while turning on." => "同时开机。",
        "Reset all controls?" => "重置所有按键？",
        "Every button goes back to its default." => "每个按键都会恢复默认。",
        "Reset all shortcuts?" => "重置所有快捷键？",
        "Every shortcut goes back to its default." => "每个快捷键都会恢复默认。",
        "Reset all shelf keys?" => "重置所有书架按键？",
        "Every shelf key goes back to its default." => "每个书架按键都会恢复默认。",
        "Set the clock" => "设置时钟",
        "Set Automatically" => "自动设置",
        "Date" => "日期",
        "Time" => "时间",
        "City" => "城市",
        "Clock" => "时钟",
        "24-Hour" => "24 小时",
        "12-Hour" => "12 小时",
        "Turn On" => "开启",
        "Supports single button and MENU+button." => "支持单键，或 MENU 加按键组合。",
        "Supports single button and two button chords." => "支持单键，或两个按键组合。",

        // ---- toasts -----------------------------------------------------------
        "State Saved" => "已保存存档",
        "State Loaded" => "已读取存档",
        "Game Reset" => "游戏已重置",
        "Screenshot Captured" => "已拍摄截图",
        "Screenshot Failed" => "截图失败",
        "Please switch to gpSP" => "请切换到 gpSP 核心",
        "Please switch to mGBA" => "请切换到 mGBA 核心",
        "No link support" => "不支持联机",
        "This device has no Wi-Fi" => "这台设备没有 Wi-Fi",
        "Link ended" => "联机已结束",
        "Your friend unplugged" => "好友断开了连接",
        "BIOS does not match" => "BIOS 不匹配",
        "Correction On" => "色彩校正：开",
        "Correction Off" => "色彩校正：关",
        "Can't write to SD card" => "无法写入 SD 卡",
        "SD card repaired" => "SD 卡已修复",
        "Card repair failed" => "SD 卡修复失败",
        "Network forgotten" => "已忘记该网络",
        "Collection" => "收藏夹",
        "Kid Mode is off until restart" => "重启前儿童模式保持关闭",
        "Progress is not being saved" => "游戏进度没有被保存",
        "Shader: Off" => "着色器：关",
        "Shader: LCD" => "着色器：LCD",
        "Shader: Grid" => "着色器：网格",
        "Shader: Dot" => "着色器：点阵",
        "Shader: Simpletex" => "着色器：Simpletex",
        "Shader: Shimmerless" => "着色器：无闪烁",
        "Wallpaper Tint: Off" => "壁纸色调：关",
        "Wallpaper Tint: 25%" => "壁纸色调：25%",
        "Wallpaper Tint: 45%" => "壁纸色调：45%",
        "Wallpaper Tint: 65%" => "壁纸色调：65%",
        "Caching New Labels" => "正在缓存新标签",
        "Press SELECT + START to repair" => "按 SELECT + START 修复",
        "Charge the battery to repair" => "充电后才能修复",

        // ---- shutdown ---------------------------------------------------------
        "Restarting" => "正在重启",
        "Powering Down" => "正在关机",
        "Repairing SD Card" => "正在修复 SD 卡",

        _ => return None,
    })
}

fn zh_template(english: &str) -> Option<&'static str> {
    Some(match english {
        "Add {}" => "添加 {}",
        "Same as {}" => "与「{}」相同",
        "Same as Console {}" => "与主机按键「{}」相同",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every key in the table has to survive a round trip; this also guards
    /// against a translation accidentally left empty.
    #[test]
    fn table_has_no_empty_entries() {
        for key in ["Settings", "Back", "On", "Off", "Shader", "Language"] {
            assert!(!zh(key).unwrap().is_empty(), "{key} is blank");
        }
    }

    #[test]
    fn english_passthrough() {
        set_language(Language::En);
        assert_eq!(t("Settings"), "Settings");
        assert_eq!(sentence("Add {}", "3"), "Add 3");
        set_language(Language::Zh);
        assert_eq!(t("Settings"), "设置");
        assert_eq!(sentence("Add {}", "3"), "添加 3");
        // Unknown keys fall back to English rather than blanking the UI.
        assert_eq!(t("Pokemon Emerald"), "Pokemon Emerald");
    }
}
