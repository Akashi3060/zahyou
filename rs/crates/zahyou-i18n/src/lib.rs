//! 画面とログの言語(日本語 / English)。
//!
//! 文字列を別のファイルへ移さず、使う場所に 2 つの言語を並べて書く:
//! `tr("日本語", "English")`、書式つきなら `trf!("…{}…", "…{}…", x)`。
//! 言語はプロセスに 1 つで、`set_lang` で切り替える(既定は日本語。Python 版もこの既定のまま)。
//! 解析の結果は言語によって変わらない。変わるのは人が読む文だけ。
#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);
static FORCED: AtomicBool = AtomicBool::new(false);

/// 表示する言語
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Ja,
    En,
}

impl Lang {
    /// gui.json に書く値
    pub fn key(self) -> &'static str {
        match self {
            Lang::Ja => "ja",
            Lang::En => "en",
        }
    }
    pub fn from_key(s: &str) -> Option<Lang> {
        match s {
            "ja" => Some(Lang::Ja),
            "en" => Some(Lang::En),
            _ => None,
        }
    }
    /// プルダウンに出す名前(どちらの言語の画面でも同じ)
    pub fn label(self) -> &'static str {
        match self {
            Lang::Ja => "日本語",
            Lang::En => "English",
        }
    }
}

pub fn set_lang(l: Lang) {
    ENGLISH.store(l == Lang::En, Ordering::Relaxed);
}

/// 起動の引数 `--lang` で決めた言語。設定(gui.json)の言語より優先する(画面の撮影・自己診断を英語で回すため)
pub fn force_lang(l: Lang) {
    FORCED.store(true, Ordering::Relaxed);
    set_lang(l);
}

pub fn is_forced() -> bool {
    FORCED.load(Ordering::Relaxed)
}

pub fn lang() -> Lang {
    if is_english() { Lang::En } else { Lang::Ja }
}

pub fn is_english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

/// 今の言語の方を返す
pub fn tr(ja: &'static str, en: &'static str) -> &'static str {
    if is_english() { en } else { ja }
}

/// 書式つきの `tr`。`trf!("{} 個", "{} files", n)` → String
#[macro_export]
macro_rules! trf {
    ($ja:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        if $crate::is_english() { format!($en $(, $arg)*) } else { format!($ja $(, $arg)*) }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch() {
        // 同じプロセスの他のテストと状態を共有するので、このテストの中で戻す
        assert_eq!(tr("あ", "a"), "あ");
        set_lang(Lang::En);
        let n = 3;
        assert_eq!(tr("あ", "a"), "a");
        assert_eq!(trf!("{n} 個", "{n} files"), "3 files");
        assert_eq!(trf!("{} 個", "{} files", n + 1), "4 files");
        set_lang(Lang::Ja);
        assert_eq!(trf!("{n} 個", "{n} files"), "3 個");
        assert_eq!(Lang::from_key("en"), Some(Lang::En));
        assert_eq!(Lang::from_key("fr"), None);
    }
}
