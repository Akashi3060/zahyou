//! 思わぬエラー(panic)と GPU のエラーの記録(errors.log)。
//!
//! - panic は worker.rs のフックがここへ渡す。設定(gui.json)と同じフォルダーの errors.log に、日時・バージョン・場所・
//!   スレッド・GPU を書く。同じ場所のエラーは 1 回の起動につき `SAME_PLACE_MAX` 件まで(毎フレーム起きても増え続けない)
//! - GPU のエラー(メモリー不足・デバイスが失われた)は、main.rs が wgpu に付けた受け口からここへ来る。画面は次のフレームで
//!   `take_gpu_errors()`・`gpu_lost()` を見る
//!
//! ここの処理は panic のフックの中から呼ばれるので、どれも panic しない書き方にする(フックの中の panic は異常終了になる)。

use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// 同じ場所のエラーを書く数の上限(1 回の起動につき)
const SAME_PLACE_MAX: u32 = 3;
/// 1 回の起動で覚える場所の数の上限
const PLACES_MAX: usize = 200;
/// これを超えたら errors.old.log に名前を変えて書き始める
const LOG_MAX_BYTES: u64 = 1_000_000;
/// エラーの文の長さの上限(とても長い文が来ても、ファイルとログの欄を埋めない)
const TEXT_MAX_CHARS: usize = 4000;

/// 記録するファイル。テストでは、設定の置き場所を差し替えたときだけ書く(利用者の errors.log に書かない)
pub fn log_path() -> Option<PathBuf> {
    if cfg!(test) && !super::settings::is_overridden() {
        return None;
    }
    Some(super::settings::settings_path().parent()?.join("errors.log"))
}

/// 長すぎる文を切る(文字の境目で)
pub fn shorten(s: &str) -> String {
    match s.char_indices().nth(TEXT_MAX_CHARS) {
        Some((i, _)) => format!("{} …", &s[..i]),
        None => s.to_string(),
    }
}

/// 日時(UTC)。例「2026-12-24 01:23:45Z」。暦の計算は Howard Hinnant の days_from_civil の逆
fn stamp() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (days, sec) = ((secs / 86_400) as i64, secs % 86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}Z", sec / 3600, sec / 60 % 60, sec % 60)
}

/// この場所のエラーを書いてよいか(同じ場所は `SAME_PLACE_MAX` 件まで)
fn may_write(place: &str) -> bool {
    static SEEN: Mutex<Vec<(String, u32)>> = Mutex::new(Vec::new());
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = seen.iter_mut().find(|s| s.0 == place) {
        s.1 = s.1.saturating_add(1);
        return s.1 <= SAME_PLACE_MAX;
    }
    if seen.len() >= PLACES_MAX {
        return false;
    }
    seen.push((place.to_string(), 1));
    true
}

/// errors.log に 1 件書く。書けなければ黙って諦める
pub fn write(kind: &str, place: &str, text: &str) {
    if !may_write(place) {
        return;
    }
    let Some(p) = log_path() else { return };
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if std::fs::metadata(&p).is_ok_and(|m| m.len() > LOG_MAX_BYTES) {
        let _ = std::fs::rename(&p, p.with_file_name("errors.old.log"));
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) {
        let thread = std::thread::current().name().unwrap_or("?").to_string();
        let gpu = crate::RENDER_INFO.get().map(String::as_str).unwrap_or("-");
        // 1 回の write でまとめて書く(ほかのスレッドの記録と混ざらないように)
        let rec = format!(
            "==== {}  zahyou {}  {kind}\nplace:  {place}\nthread: {thread}\ngpu:    {gpu}\n{}\n\n",
            stamp(),
            crate::APP_VER,
            shorten(text).trim_end()
        );
        let _ = f.write_all(rec.as_bytes());
    }
}

/// 画面のログに出す「記録した場所」の行
pub fn where_logged() -> Option<String> {
    log_path().map(|p| zahyou_i18n::trf!("   記録: {}", "   Recorded in: {}", p.display()))
}

// ================================================================ GPU ===

/// 画面のログへまだ出していない GPU のエラー
static GPU_ERRORS: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// GPU のデバイスが失われた(ドライバーの更新・リセットなど)
static GPU_LOST: AtomicBool = AtomicBool::new(false);
/// ウィンドウを閉じた(このあとデバイスが片付くのは異常ではない)
static CLOSED: AtomicBool = AtomicBool::new(false);

/// wgpu が「誰も受け取らないエラー」を渡してくる所(main.rs で付ける)。wgpu の既定はここで panic = アプリの終了
pub fn on_gpu_error(text: &str) {
    let first = shorten(text.trim());
    write("GPU error", "wgpu", &first);
    let mut q = GPU_ERRORS.lock().unwrap_or_else(|e| e.into_inner());
    // 毎フレーム起きうるので、覚えるのは少しだけ
    if q.len() < 3 {
        q.push(first);
    }
}

/// GPU のデバイスが失われた知らせ
pub fn on_gpu_lost(reason: &str) {
    if CLOSED.load(Ordering::Acquire) {
        return;
    }
    write("GPU lost", "wgpu device", reason);
    GPU_LOST.store(true, Ordering::Release);
}

/// ウィンドウを閉じる(このあとの「デバイスが失われた」は数えない)
pub fn window_closed() {
    CLOSED.store(true, Ordering::Release);
}

/// 前に見てから起きた GPU のエラー
pub fn take_gpu_errors() -> Vec<String> {
    std::mem::take(&mut *GPU_ERRORS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// GPU のデバイスが失われたか
pub fn gpu_lost() -> bool {
    GPU_LOST.load(Ordering::Acquire)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 日時の形() {
        let s = stamp();
        assert_eq!(s.len(), 20, "{s}");
        let y: i32 = s[..4].parse().unwrap();
        assert!((2026..2200).contains(&y), "{s}");
        let (m, d): (u32, u32) = (s[5..7].parse().unwrap(), s[8..10].parse().unwrap());
        assert!((1..=12).contains(&m) && (1..=31).contains(&d), "{s}");
    }

    #[test]
    fn 長い文は文字の境目で切る() {
        let s = "あ".repeat(TEXT_MAX_CHARS + 10);
        let t = shorten(&s);
        assert_eq!(t.chars().count(), TEXT_MAX_CHARS + 2);
        assert_eq!(shorten("短い"), "短い");
    }

    #[test]
    fn 同じ場所は三件まで() {
        let p = "test-same-place.rs:1";
        assert_eq!((0..10).filter(|_| may_write(p)).count(), SAME_PLACE_MAX as usize);
        assert!(may_write("test-same-place.rs:2"));
    }
}
