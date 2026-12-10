//! The words the game says, in English and Simplified Chinese, and the glyphs
//! they need. English is the fallback when no face with Chinese is available.

/// Every message, as `(English, Simplified Chinese)`.
pub const TITLE: (&str, &str) = ("Egg Guard", "护蛋小恐龙");
pub const TAGLINE: (&str, &str) = ("Keep the eggs in the nest safe", "守住窝里的蛋");
pub const PRESS_A: (&str, &str) = ("Press A to start", "按 A 开始");
pub const BEST: (&str, &str) = ("Best", "最高分");
pub const SCORE: (&str, &str) = ("Score", "分数");
pub const WAVE: (&str, &str) = ("Wave", "波");
pub const ROAR: (&str, &str) = ("Roar", "吼叫");
pub const ROAR_READY: (&str, &str) = ("B ready", "B 就绪");
pub const CONTROLS: (&str, &str) = ("D-pad walk · A charge · B roar", "十字键走动 · A 冲撞 · B 吼叫");
pub const PAUSED: (&str, &str) = ("Paused", "已暂停");
pub const PAUSE_HINT: (&str, &str) = ("A resume · B title", "A 继续 · B 回标题");
pub const OVER: (&str, &str) = ("The eggs are gone", "蛋全被吃掉了");
pub const AGAIN: (&str, &str) = ("A try again · B title", "A 再来一次 · B 回标题");
pub const HIT: (&str, &str) = ("Combo", "连击");
pub const WAVE_IN: (&str, &str) = ("Wave", "第");
pub const WAVE_OUT: (&str, &str) = ("", "波");

/// The pair for the current language: Chinese only when a face can draw it.
pub fn pick(chinese: bool, pair: (&'static str, &'static str)) -> &'static str {
    if chinese {
        pair.1
    } else {
        pair.0
    }
}

/// Whether the player's language is Chinese, from `GIZLET_LANG`, or in a browser
/// from the page's own language.
pub fn wants_chinese() -> bool {
    if std::env::var("GIZLET_LANG").map(|tag| tag.to_lowercase().starts_with("zh")).unwrap_or(false) {
        return true;
    }
    #[cfg(target_os = "emscripten")]
    {
        unsafe extern "C" {
            fn emscripten_run_script_int(script: *const std::ffi::c_char) -> i32;
        }
        let script = c"String(navigator.language).toLowerCase().startsWith('zh') ? 1 : 0";
        return unsafe { emscripten_run_script_int(script.as_ptr()) == 1 };
    }
    #[cfg(not(target_os = "emscripten"))]
    false
}

/// Every character the game may draw, so the atlas holds them all.
pub fn codepoints() -> Vec<i32> {
    let mut points: Vec<i32> = Vec::new();
    let pairs = [
        TITLE, TAGLINE, PRESS_A, BEST, SCORE, WAVE, ROAR, ROAR_READY, CONTROLS, PAUSED, PAUSE_HINT, OVER, AGAIN,
        HIT, WAVE_IN, WAVE_OUT,
    ];
    for (english, chinese) in pairs {
        for text in [english, chinese] {
            points.extend(text.chars().map(|c| c as i32));
        }
    }
    for c in "0123456789 x·/+-.,:!?ABCDEFGIKLNOPRSTUVWY".chars() {
        points.push(c as i32);
    }
    points.push('×' as i32);
    points.sort_unstable();
    points.dedup();
    points
}
