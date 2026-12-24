//! 設定(%LOCALAPPDATA%\zahyou\gui.json)。v6 と同じキー・同じ形で読み書きする。
//!
//! - UTF-8(BOM なし)の JSON。Python の `json.dump(ensure_ascii=False, indent=1)` と同じ書き方
//! - 方法(`solve`)は表示文字列で保存する(v6 と同じ)。ただし「オフラインのみ」は v6 の文言「オフライン (WSL) のみ」で
//!   書き(v6 に戻したときに「自動」へ戻らないように。`Solve::stored_label`)、読むときに読み替える
//! - 文字列は空でないときだけ反映する(v6 の癖をそのまま引き継ぐ: 天体名を空にして閉じると次は既定に戻る)
//! - 書けないときは黙って諦める
//! - v7 で足したキー `api_key`(nova.astrometry.net の API キー)は v6 の gui.json には無い。無い・文字列でないときは
//!   初めの値(環境変数 ASTROMETRY_API_KEY、無ければ作者の既定のキー)。ほかの文字列と違い、空でもそのまま覚える
//!   (利用者が消して空にしたら空のまま = オンラインに問い合わせない)。v6 は自分の知るキーだけを書き直すので、
//!   v6 を使うと消える(次に v7 を開くと初めの値に戻る)

use std::path::PathBuf;

use serde_json::{Map, Value};
use zahyou_net::nova::ApiKey;

use super::theme::ThemeName;
use zahyou_i18n::Lang;

/// 目標の指定のしかた(gui.json の "mode")
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    StarName,
    Coords,
    None,
}

impl Mode {
    pub fn key(self) -> &'static str {
        match self {
            Mode::StarName => "STAR_NAME",
            Mode::Coords => "COORDS",
            Mode::None => "NONE",
        }
    }
    pub fn from_key(s: &str) -> Option<Mode> {
        match s {
            "STAR_NAME" => Some(Mode::StarName),
            "COORDS" => Some(Mode::Coords),
            "NONE" => Some(Mode::None),
            _ => None,
        }
    }
}

/// 解析の方法(画面の表示文字列とコード)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Solve {
    Auto,
    Online,
    Offline,
}

/// 選択肢(表示の文言, 値)。並びは画面のコンボボックスの順
pub const SOLVE_CHOICES: [(&str, Solve); 3] = [
    ("自動 (インターネットがあれば使う)", Solve::Auto),
    ("オンラインのみ", Solve::Online),
    ("オフラインのみ", Solve::Offline),
];
pub const SOLVE_DEFAULT: &str = "自動 (インターネットがあれば使う)";
/// 旧い文言 → 今の文言(読み替えないと、v6 で「オフライン」を選んでいた人が黙って「自動」に戻る)
pub const SOLVE_RENAMED: [(&str, &str); 1] = [("オフライン (WSL) のみ", "オフラインのみ")];

impl Solve {
    pub fn label(self) -> &'static str {
        SOLVE_CHOICES.iter().find(|(_, s)| *s == self).map(|(l, _)| *l).unwrap_or(SOLVE_DEFAULT)
    }
    /// 画面に出す名前(今の言語)。`label()` は gui.json に書く文言(日本語のまま)なので、画面には出さずこちらを使う
    pub fn display(self) -> &'static str {
        match self {
            Solve::Auto => zahyou_i18n::tr("自動 (インターネットがあれば使う)", "Auto (use the internet if available)"),
            Solve::Online => zahyou_i18n::tr("オンラインのみ", "Online only"),
            Solve::Offline => zahyou_i18n::tr("オフラインのみ", "Offline only"),
        }
    }
    pub fn from_label(s: &str) -> Option<Solve> {
        let s = SOLVE_RENAMED.iter().find(|(old, _)| *old == s).map(|(_, new)| *new).unwrap_or(s);
        SOLVE_CHOICES.iter().find(|(l, _)| *l == s).map(|(_, v)| *v)
    }
    /// gui.json に書く文言。v6 の文言が別のもの(「オフラインのみ」= v6 の「オフライン (WSL) のみ」)は v6 の文言で書く。
    /// v7 は β の間 v6 と並べて使われ、v6 へ戻す人がいる。v6 は知らない文言を「自動」に戻すので、今の文言で書くと
    /// オフラインを選んでいた人が v6 に戻したとたん、黙って nova.astrometry.net へ問い合わせるようになる
    /// (v6 も既定の API キーを持つ)。v7 は読むときに読み替える(from_label)。v6 を配らなくなったら label() に戻してよい
    pub fn stored_label(self) -> &'static str {
        let now = self.label();
        SOLVE_RENAMED.iter().find(|(_, new)| *new == now).map(|(old, _)| *old).unwrap_or(now)
    }
}

/// 結果をどの表示で出すか(gui.json の "result_tab")
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultTab {
    Orig,
    NorthUp,
    Log,
}

impl ResultTab {
    pub fn key(self) -> &'static str {
        match self {
            ResultTab::Orig => "orig",
            ResultTab::NorthUp => "northup",
            ResultTab::Log => "log",
        }
    }
    pub fn from_key(s: &str) -> Option<ResultTab> {
        match s {
            "orig" => Some(ResultTab::Orig),
            "northup" => Some(ResultTab::NorthUp),
            "log" => Some(ResultTab::Log),
            _ => None,
        }
    }
}

pub const DEFAULT_INDEX_DIR: &str = r"C:\AstrometryData";

/// 画面の入力欄の値(v6 の Tk 変数に当たる)。数値も文字列のまま持つ(保存も文字列)。
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub mode: Mode,
    pub name: String,
    pub ra: String,
    pub dec: String,
    pub focal: String,
    pub solve: Solve,
    pub radius: String,
    pub t_online: String,
    pub t_offline: String,
    pub indexdir: String,
    pub sensor: String,
    pub image: String,
    pub hint: bool,
    pub marks: bool,
    pub ignore: bool,
    pub theme: ThemeName,
    /// 画面とログの言語(gui.json の "lang"。v13 で足した。無ければ日本語)
    pub lang: Lang,
    pub update_auto: bool,
    pub result_tab: ResultTab,
    /// nova.astrometry.net の API キー(gui.json の "api_key"。Debug では伏せ字)
    pub api_key: ApiKey,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mode: Mode::StarName,
            name: "UCAC4 660-021020".into(),
            ra: "04h 07m 38.877s".into(),
            dec: "+41d 59m 10.512s".into(),
            focal: String::new(),
            solve: Solve::Auto,
            radius: "5.0".into(),
            t_online: "120".into(),
            t_offline: "300".into(),
            indexdir: DEFAULT_INDEX_DIR.into(),
            sensor: String::new(),
            image: String::new(),
            hint: true,
            marks: true,
            ignore: true,
            theme: ThemeName::Light,
            lang: Lang::Ja,
            update_auto: true,
            result_tab: ResultTab::Orig,
            // 初めて起動したとき: 環境変数 ASTROMETRY_API_KEY、無ければ作者の既定のキー
            api_key: ApiKey::initial(),
        }
    }
}

/// 設定ファイルの差し替え先(自己診断・画面の撮影で使う。環境変数は Rust 2024 では書き換えにくいので)
static OVERRIDE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// 設定ファイルを別の場所にする(起動直後に 1 回だけ)
pub fn override_path(p: PathBuf) {
    let _ = OVERRIDE.set(p);
}

/// 設定の置き場所を差し替えてあるか(テスト・自己診断・画面の撮影)
pub fn is_overridden() -> bool {
    OVERRIDE.get().is_some() || std::env::var_os("ZAHYOU_SETTINGS").is_some()
}

/// 既定の置き場所(%LOCALAPPDATA%\zahyou\gui.json。LOCALAPPDATA が無ければ ~)。
/// 環境変数 ZAHYOU_SETTINGS で別のファイルにできる(自己診断と画面の撮影は利用者の設定に触れないため)。
pub fn settings_path() -> PathBuf {
    if let Some(p) = OVERRIDE.get() {
        return p.clone();
    }
    if let Some(p) = std::env::var_os("ZAHYOU_SETTINGS") {
        return PathBuf::from(p);
    }
    settings_dir().join("gui.json")
}

/// 設定と記憶(cache.json)の置き場所
pub fn settings_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("zahyou")
}

impl Settings {
    /// 読む。読めなければ既定値(v6 と同じく黙って)。
    pub fn load() -> Settings {
        Settings::load_from(&settings_path())
    }

    fn load_from(path: &std::path::Path) -> Settings {
        let text = std::fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        if !text.trim().is_empty() && !is_object(&text) {
            // 壊れた設定は既定値で始めて、次の保存で上書きしてしまう。API キーなどを取り出せるように、別の名前で残す
            let _ = std::fs::rename(path, path.with_file_name("gui.broken.json"));
        }
        Settings::from_json(&text)
    }

    /// JSON の中身から作る(壊れていれば既定値)。
    pub fn from_json(text: &str) -> Settings {
        let mut s = Settings::default();
        let d: Map<String, Value> = match serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}')) {
            Ok(Value::Object(m)) => m,
            _ => return s,
        };
        let get_str = |k: &str| -> Option<String> {
            match d.get(k) {
                // 極端に長い値は読まない(1 行の欄に何 MB も入ると、描画の領域が GPU の上限を超える)
                Some(Value::String(v)) if !v.is_empty() && v.len() <= 4 * MAX_PATH_CHARS => Some(v.clone()),
                _ => None,
            }
        };
        let get_bool = |k: &str| -> Option<bool> {
            match d.get(k) {
                Some(Value::Bool(b)) => Some(*b),
                _ => None,
            }
        };
        if let Some(m) = get_str("mode").and_then(|v| Mode::from_key(&v)) {
            s.mode = m;
        }
        for (k, slot) in [
            ("name", &mut s.name),
            ("ra", &mut s.ra),
            ("dec", &mut s.dec),
            ("focal", &mut s.focal),
            ("radius", &mut s.radius),
            ("t_online", &mut s.t_online),
            ("t_offline", &mut s.t_offline),
            ("indexdir", &mut s.indexdir),
            ("sensor", &mut s.sensor),
            ("image", &mut s.image),
        ] {
            if let Some(v) = get_str(k) {
                *slot = v;
            }
        }
        // 知らない文言は既定(自動)に戻す。旧い文言は読み替える
        if let Some(v) = get_str("solve") {
            s.solve = Solve::from_label(&v).unwrap_or(Solve::Auto);
        }
        for (k, slot) in [
            ("hint", &mut s.hint),
            ("marks", &mut s.marks),
            ("ignore", &mut s.ignore),
            ("update_auto", &mut s.update_auto),
        ] {
            if let Some(b) = get_bool(k) {
                *slot = b;
            }
        }
        if let Some(t) = get_str("theme").and_then(|v| ThemeName::from_key(&v)) {
            s.theme = t;
        }
        if let Some(l) = get_str("lang").and_then(|v| Lang::from_key(&v)) {
            s.lang = l;
        }
        if let Some(t) = get_str("result_tab").and_then(|v| ResultTab::from_key(&v)) {
            s.result_tab = t;
        }
        // API キーは空でも覚える(利用者が空にした)。無い・文字列でなければ初めの値のまま
        if let Some(Value::String(k)) = d.get("api_key") {
            s.api_key = ApiKey::new(k.clone());
        }
        s
    }

    /// v6 と同じ順・同じ形の JSON(indent=1、日本語はそのまま)。
    pub fn to_json(&self) -> String {
        let mut m = Map::new();
        let st = |v: &str| Value::String(v.to_string());
        m.insert("mode".into(), st(self.mode.key()));
        m.insert("name".into(), st(&self.name));
        m.insert("ra".into(), st(&self.ra));
        m.insert("dec".into(), st(&self.dec));
        m.insert("focal".into(), st(&self.focal));
        // v6 と行き来できるよう v6 の文言で書く(Solve::stored_label)
        m.insert("solve".into(), st(self.solve.stored_label()));
        m.insert("radius".into(), st(&self.radius));
        m.insert("t_online".into(), st(&self.t_online));
        m.insert("t_offline".into(), st(&self.t_offline));
        m.insert("indexdir".into(), st(&self.indexdir));
        m.insert("sensor".into(), st(&self.sensor));
        m.insert("image".into(), st(&self.image));
        m.insert("hint".into(), Value::Bool(self.hint));
        m.insert("marks".into(), Value::Bool(self.marks));
        m.insert("ignore".into(), Value::Bool(self.ignore));
        m.insert("theme".into(), st(self.theme.key()));
        m.insert("update_auto".into(), Value::Bool(self.update_auto));
        m.insert("result_tab".into(), st(self.result_tab.key()));
        // v7 で足したキー(v6 のキーの並びのあと)
        m.insert("api_key".into(), st(self.api_key.expose()));
        // v13 で足したキー
        m.insert("lang".into(), st(self.lang.key()));
        let mut buf = Vec::new();
        let fmt = serde_json::ser::PrettyFormatter::with_indent(b" ");
        let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
        if serde::Serialize::serialize(&Value::Object(m), &mut ser).is_err() {
            return String::new();
        }
        String::from_utf8(buf).unwrap_or_default()
    }

    /// 書く。書けなければ黙って諦める(v6 と同じ)。
    pub fn save(&self) {
        self.save_to(&settings_path());
    }

    fn save_to(&self, path: &std::path::Path) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        // 一時ファイルに書いてから付け替える(書いている途中で電源が切れても、前の設定が残る)
        let _ = zahyou_net::cache::write_atomic(path, self.to_json().as_bytes());
    }
}

/// パスの欄に入れられる文字数(Windows の長いパスの上限)
pub const MAX_PATH_CHARS: usize = 32_767;

fn is_object(text: &str) -> bool {
    matches!(serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}')), Ok(Value::Object(_)))
}

/// 画面の今の値(描画の途中で止まったときに保存する)
static LATEST: std::sync::Mutex<Option<Settings>> = std::sync::Mutex::new(None);

/// 画面の今の値を覚える(値が変わったフレームで呼ぶ)
pub fn remember(s: &Settings) {
    *LATEST.lock().unwrap_or_else(|e| e.into_inner()) = Some(s.clone());
}

/// 覚えた値を保存する(画面が止まって、アプリから保存できないとき)
pub fn save_remembered() {
    if let Some(s) = LATEST.lock().unwrap_or_else(|e| e.into_inner()).take() {
        s.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 壊れた設定は別の名前で残す() {
        let d = std::env::temp_dir().join(format!("zahyou-test-settings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("gui.json");
        // 無い・空のときは、残すものが無い
        assert_eq!(Settings::load_from(&p), Settings::default());
        std::fs::write(&p, "").unwrap();
        assert_eq!(Settings::load_from(&p), Settings::default());
        assert!(!d.join("gui.broken.json").exists());
        // 書きかけ・文字にならないバイト
        for bad in [&b"{\"image\": \"C:/a.fits\", \"ra"[..], &b"\xff\xfe\x00\x01"[..], &b"[1, 2]"[..]] {
            std::fs::write(&p, bad).unwrap();
            assert_eq!(Settings::load_from(&p), Settings::default());
            assert_eq!(std::fs::read(d.join("gui.broken.json")).unwrap(), bad);
            assert!(!p.exists());
        }
        // 書いて読むと同じ。途中のファイルは残らない
        let s = Settings { name: "Vega".into(), image: r"D:\写真\a.fits".into(), ..Default::default() };
        s.save_to(&p);
        assert_eq!(Settings::load_from(&p), s);
        let left: Vec<_> = std::fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(left.len(), 2, "{left:?}");
        // 極端に長い値は読まない
        let long = "x".repeat(3_000_000);
        std::fs::write(&p, format!(r#"{{"name": "{long}", "ra": "12 34"}}"#)).unwrap();
        let s = Settings::load_from(&p);
        assert!(s.name.len() < 1000);
        assert_eq!(s.ra, "12 34");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn 旧い文言を読み替える() {
        let s = Settings::from_json(r#"{"solve": "オフライン (WSL) のみ", "mode": "NONE", "hint": false}"#);
        assert_eq!(s.solve, Solve::Offline);
        assert_eq!(s.mode, Mode::None);
        assert!(!s.hint);
        let s = Settings::from_json(r#"{"solve": "知らない文言"}"#);
        assert_eq!(s.solve, Solve::Auto);
    }

    #[test]
    fn 方法は_v6_の文言で書く() {
        // v6(main:gui/zahyou_gui.py の SOLVE_CHOICES)が知っている文言
        const V6: [&str; 3] = ["自動 (インターネットがあれば使う)", "オンラインのみ", "オフライン (WSL) のみ"];
        for (label, solve) in SOLVE_CHOICES {
            let s = Settings { solve, ..Default::default() };
            let j = s.to_json();
            let v: Value = serde_json::from_str(&j).unwrap();
            let stored = v["solve"].as_str().unwrap();
            assert!(V6.contains(&stored), "{label} を v6 の知らない文言 {stored} で書いた");
            // v7 で読み直すと同じ方法に戻る
            assert_eq!(Settings::from_json(&j).solve, solve);
        }
        assert_eq!(Solve::Offline.stored_label(), "オフライン (WSL) のみ");
        assert_eq!(Solve::Offline.label(), "オフラインのみ");
    }

    #[test]
    fn 空の文字列は既定のまま() {
        let s = Settings::from_json(r#"{"name": "", "ra": 3}"#);
        assert_eq!(s.name, "UCAC4 660-021020");
        assert_eq!(s.ra, "04h 07m 38.877s");
    }

    #[test]
    fn 壊れた設定は既定値() {
        assert_eq!(Settings::from_json("{"), Settings::default());
        assert_eq!(Settings::from_json("[1,2]"), Settings::default());
        assert_eq!(Settings::from_json(""), Settings::default());
    }

    #[test]
    fn v6_と同じ形で書く() {
        let s = Settings::default();
        let j = s.to_json();
        // Python の json.dump(indent=1, ensure_ascii=False) と同じ。v7 で足した api_key は v6 のキーのあと
        assert!(j.starts_with("{\n \"mode\": \"STAR_NAME\",\n \"name\": \"UCAC4 660-021020\",\n"));
        assert!(j.contains("\"solve\": \"自動 (インターネットがあれば使う)\""));
        assert!(j.contains("\"indexdir\": \"C:\\\\AstrometryData\""));
        assert!(j.contains("\"result_tab\": \"orig\",\n \"api_key\": \""));
        // キーの値は文に書かない(assert! は失敗しても式しか書かない)。v13 で足した lang は api_key のあと
        assert!(j.ends_with(&format!("\"api_key\": \"{}\",\n \"lang\": \"ja\"\n}}", s.api_key.expose())));
        assert_eq!(Settings::from_json(&j), s);
    }

    #[test]
    fn api_キーは初めは既定_空にしたら空のまま() {
        use zahyou_net::nova::DEFAULT_API_KEY;
        // gui.json が無い(初めて起動)・v6 の gui.json(api_key が無い)・文字列でない → 初めの値
        let initial = zahyou_net::nova::initial_api_key();
        for text in ["", "{", r#"{"name": "M42"}"#, r#"{"api_key": 3}"#, r#"{"api_key": null}"#] {
            let s = Settings::from_json(text);
            assert!(s.api_key.expose() == initial, "初めの値にならない: {text}");
        }
        if zahyou_net::api_key_from_env().is_none() {
            assert!(Settings::default().api_key.is_default(), "環境変数が無いのに既定のキーでない");
            assert!(Settings::default().api_key.expose() == DEFAULT_API_KEY);
        }
        // 利用者が消して空にしたら空のまま覚える(ほかの文字列の欄と違う)
        let mut s = Settings { api_key: ApiKey::new(""), ..Default::default() };
        let back = Settings::from_json(&s.to_json());
        assert!(back.api_key.expose().is_empty(), "空にしたキーが初めの値に戻った");
        assert_eq!(back, s);
        // 自分のキーも覚える
        s.api_key = ApiKey::new("my-own-key-0123");
        assert_eq!(Settings::from_json(&s.to_json()).api_key, ApiKey::new("my-own-key-0123"));
        // Debug(テストの失敗の表示)にキーの値が出ない
        let shown = format!("{:?}", Settings::default());
        assert!(!shown.contains(DEFAULT_API_KEY) && !shown.contains(&initial), "Settings の Debug に API キーの値が出た");
        assert!(shown.contains("api_key: ApiKey(<伏せ字 "), "伏せ字の表示が無い");
    }
}
