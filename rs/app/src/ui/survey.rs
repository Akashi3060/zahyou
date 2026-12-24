//! インデックスファイルの状態調べ(Python の gui/zahyou_env.py の index_state / survey / report / prepare_all)。
//!
//! 画面のコードは書かない(log の関数だけ受け取る)。ダウンロードそのものは zahyou-net の fetch_index。
//! 検査は zahyou-net の軽い検査(大きさ・ENDIAN・INDEXID・HEALPIX)のあとに zahyou-index の検査
//! (解析で使う表がそろっているか)も通す。解析の目録と同じ判定になる。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use zahyou_i18n::{tr, trf};
use zahyou_net::{human, index_names, parse_index_name, scale_fov};

/// 置き場所の走査の結果(Python の index_state)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IndexState {
    pub dir: PathBuf,
    /// index-*.fits の数
    pub files: usize,
    /// 合計の大きさ [byte]
    pub bytes: u64,
    /// ファイルが全部そろっているスケール(survey のあとは「検査にも通ったスケール」)
    pub scales: Vec<u32>,
    /// 一部だけあるスケール {スケール: ある数}
    pub partial: BTreeMap<u32, usize>,
    /// ファイルがあるスケールの画角の範囲 [分角]
    pub fov: Option<(f64, f64)>,
    pub ok: bool,
    pub names: Vec<String>,
}

/// 検査の結果
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CheckState {
    pub ok: bool,
    pub checked: usize,
    pub bad: Vec<(String, String)>,
}

/// クロスマッチ表(Gaia DR4、任意)の状態
#[derive(Clone, Debug, Default, PartialEq)]
pub enum GaiaTable {
    /// 無い
    #[default]
    Missing,
    /// 使える(星の数)
    Ok(u64),
    /// 壊れている(理由)
    Broken(String),
    /// ダウンロードの途中(.part の大きさ)
    Partial(u64),
}

/// survey の結果(画面の表とログに出す)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Survey {
    pub index: IndexState,
    pub check: CheckState,
    /// オフライン解析できるか(検査に通ったインデックスファイルが 1 本でもある)
    pub ready: bool,
    pub notes: Vec<String>,
    /// クロスマッチ表
    pub gaia: GaiaTable,
}

/// クロスマッチ表の状態を調べる(ヘッダーと長さだけ見る。中身の SHA256 はダウンロードのときに確かめる)。
pub fn gaia_table(index_dir: &Path) -> GaiaTable {
    match zahyou_net::table_state(index_dir) {
        Ok(Some(n)) => GaiaTable::Ok(n),
        Err(e) => GaiaTable::Broken(e),
        Ok(None) => {
            let part = index_dir.join(format!("{}.part", zahyou_net::gaia_local::FILE_NAME));
            match std::fs::metadata(part) {
                Ok(m) => GaiaTable::Partial(m.len()),
                Err(_) => GaiaTable::Missing,
            }
        }
    }
}

/// 表の 1 行に出す文。(OK か, 文)
pub fn gaia_row(t: &GaiaTable) -> (Option<bool>, String) {
    match t {
        GaiaTable::Ok(n) if *n >= 100_000_000 => (Some(true), match zahyou_i18n::lang() {
            zahyou_i18n::Lang::Ja => format!("{:.2} 億個の星", *n as f64 / 1e8),
            zahyou_i18n::Lang::En => format!("{:.0} million stars", *n as f64 / 1e6),
        }),
        GaiaTable::Ok(n) => (Some(true), match zahyou_i18n::lang() {
            zahyou_i18n::Lang::Ja => format!("{:.0} 万個の星", *n as f64 / 1e4),
            zahyou_i18n::Lang::En => format!("{:.2} million stars", *n as f64 / 1e6),
        }),
        GaiaTable::Missing => (Some(false), tr("入っていません (無くても解析できます)", "Not installed (analysis works without it)").into()),
        GaiaTable::Partial(b) => (Some(false), trf!("ダウンロードの途中 ({})", "Download in progress ({})", human(*b as f64))),
        GaiaTable::Broken(_) => (Some(false), tr("壊れています。ダウンロードし直してください", "Corrupted. Please download it again").into()),
    }
}

/// 置き場所を走査する(中身は見ない)。
pub fn index_state(index_dir: &Path) -> IndexState {
    let mut st = IndexState { dir: index_dir.to_path_buf(), ..Default::default() };
    let Ok(rd) = std::fs::read_dir(index_dir) else {
        return st;
    };
    let mut names: Vec<String> = rd
        // 読めなくなったところでやめる(flatten で読み飛ばすと、外したドライブでは同じ Err が返り続けて終わらない)
        .map_while(Result::ok)
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            parse_index_name(&n).map(|_| n)
        })
        .collect();
    names.sort();
    let mut count: BTreeMap<u32, usize> = BTreeMap::new();
    for name in &names {
        st.files += 1;
        st.bytes += std::fs::metadata(index_dir.join(name)).map(|m| m.len()).unwrap_or(0);
        if let Some((s, _)) = parse_index_name(name) {
            *count.entry(s).or_insert(0) += 1;
        }
    }
    st.names = names;
    st.scales = count.iter().filter(|(s, n)| **n >= index_names(**s).len()).map(|(s, _)| *s).collect();
    st.partial = count.iter().filter(|(s, n)| **n < index_names(**s).len()).map(|(s, n)| (*s, *n)).collect();
    let covered: Vec<(f64, f64)> = count.keys().filter_map(|s| scale_fov(*s)).collect();
    if !covered.is_empty() {
        let lo = covered.iter().map(|c| c.0).fold(f64::INFINITY, f64::min);
        let hi = covered.iter().map(|c| c.1).fold(f64::NEG_INFINITY, f64::max);
        st.fov = Some((lo, hi));
    }
    st.ok = st.files > 0;
    st
}

/// 1 本の検査(軽い検査 + zahyou-index の検査)。同じファイルは大きさと更新時刻が変わるまで調べ直さない。
pub fn check_file(path: &Path) -> Result<(), String> {
    zahyou_net::check_index_file_full(path)
}

/// インデックスファイルを走査して、1 本ずつ検査する。
pub fn survey(index_dir: &Path) -> Survey {
    let mut idx = index_state(index_dir);
    // 253 本でも速い(ヘッダーだけ)が、並列にしておく
    use rayon::prelude::*;
    let bad: Vec<(String, String)> = idx
        .names
        .par_iter()
        .filter_map(|name| check_file(&index_dir.join(name)).err().map(|why| (name.clone(), why)))
        .collect();
    let bad_scales: Vec<u32> = bad.iter().filter_map(|(n, _)| parse_index_name(n).map(|p| p.0)).collect();
    idx.scales.retain(|s| !bad_scales.contains(s));
    let good = idx.files - bad.len();
    let mut notes = Vec::new();
    if !idx.ok {
        notes.push(trf!(
            "{} にインデックスファイル (index-*.fits) がありません。",
            "There are no index files (index-*.fits) in {}.",
            index_dir.display()
        ));
    }
    for (s, n) in &idx.partial {
        notes.push(trf!(
            "index-{s} は {} ファイル中 {n} しかありません (ダウンロードを途中で止めたもの)。もう一度ダウンロードすれば続きから補います。",
            "index-{s} has only {n} of {} files (the download was stopped partway). Downloading again will resume and fill in the rest.",
            index_names(*s).len()
        ));
    }
    if !bad.is_empty() {
        notes.push(trf!(
            "中身のおかしいインデックスファイルが {} 個あります (解析では読み飛ばします)。そのスケールをダウンロードし直してください。",
            "{} index files have damaged contents (they are skipped in analysis). Please download those scales again.",
            bad.len()
        ));
        for (name, why) in bad.iter().take(5) {
            notes.push(format!("  {name}: {why}"));
        }
        if bad.len() > 5 {
            notes.push(trf!("  ほか {} 個", "  and {} more", bad.len() - 5));
        }
    }
    let check = CheckState { ok: idx.files > 0 && bad.is_empty(), checked: idx.files, bad };
    let gaia = gaia_table(index_dir);
    if let GaiaTable::Broken(why) = &gaia {
        notes.push(trf!(
            "クロスマッチ表が読めません ({why})。[準備] の「クロスマッチ表をダウンロード」でダウンロードし直してください。",
            "The crossmatch table cannot be read ({why}). Download it again with \"Download the crossmatch table\" on the [Setup] tab."
        ));
    }
    Survey { index: idx, check, ready: good > 0, notes, gaia }
}

/// 画角の範囲を Python の `{x:g}` と同じ形で(4.0 → "4"、2.8 → "2.8")
pub fn g(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e15 {
        format!("{}", x as i64)
    } else {
        let s = format!("{x}");
        s
    }
}

/// survey の結果をログに書く(Python の report)。
pub fn report(st: &Survey, log: &dyn Fn(&str)) {
    let idx = &st.index;
    let chk = &st.check;
    if idx.ok {
        log(&trf!(
            "  インデックス : {} ファイル / {}  ({})",
            "  Index files    : {} files / {}  ({})",
            idx.files,
            human(idx.bytes as f64),
            idx.dir.display()
        ));
    } else {
        log(&trf!("  インデックス : ありません  ({})", "  Index files    : none  ({})", idx.dir.display()));
    }
    if chk.checked > 0 {
        if chk.bad.is_empty() {
            log(&trf!("  検査         : {} ファイルとも正常", "  Verification   : all {} files OK", chk.checked));
        } else {
            log(&trf!("  検査         : {} / {} ファイルに問題", "  Verification   : {} of {} files have problems", chk.bad.len(), chk.checked));
        }
    }
    if let Some((lo, hi)) = idx.fov {
        log(&trf!("  解ける画角   : {}′ 〜 {}′", "  Solvable field : {}′ to {}′", g(lo), g(hi)));
    }
    log(&trf!("  クロスマッチ表 : {}", "  Crossmatch table : {}", gaia_row(&st.gaia).1));
    for m in &st.notes {
        log(&format!("  ⚠️ {m}"));
    }
}

/// スケールの一覧をログ用に「[5202, 5203]」の形で(Python の list の repr と同じ)
pub fn list_repr(v: &[u32]) -> String {
    let inner: Vec<String> = v.iter().map(|s| s.to_string()).collect();
    format!("[{}]", inner.join(", "))
}

/// 「まとめて準備」でそろえるスケールのうち、まだ無いもの(scales が空ならおすすめのスケール。小さい順)。
pub fn need_scales(scales: &[u32], have: &[u32]) -> Vec<u32> {
    let mut want: Vec<u32> = if scales.is_empty() { zahyou_net::recommended_scales() } else { scales.to_vec() };
    want.sort_unstable();
    want.dedup();
    want.into_iter().filter(|s| !have.contains(s)).collect()
}

/// スケール → ダウンロードするファイル名
pub fn names_of(scales: &[u32]) -> Vec<String> {
    scales.iter().flat_map(|s| index_names(*s)).collect()
}

/// 「まとめて準備」。足りないスケールをダウンロードして、検査する(Python の prepare_all)。戻り値は survey。
///
/// scales を渡せばそのスケールを、空ならおすすめのスケール(画角 4′ 以上)をそろえる。そろって検査に通っているスケールはダウンロードしない。
/// allowed: 利用者に容量を見せて了承を得たスケール(画面が押したときに数え直したもの)。渡されていて、ここで数え直した
/// 足りないスケールがそれより多ければ、ダウンロードせずに止める(了承していない量をダウンロードしない)。
pub fn prepare_all(
    index_dir: &Path,
    scales: &[u32],
    allowed: Option<&[u32]>,
    log: &dyn Fn(&str),
    progress: &dyn Fn(u64, u64),
    stop: &dyn Fn() -> bool,
) -> Survey {
    let sep = "=".repeat(56);
    log(&sep);
    log(tr("1. インデックスファイル", "1. Index files"));
    let st = survey(index_dir);
    let need = need_scales(scales, &st.index.scales);
    let extra: Vec<u32> = need.iter().copied().filter(|s| allowed.is_some_and(|a| !a.contains(s))).collect();
    if !extra.is_empty() {
        let list: Vec<String> = extra.iter().map(|s| s.to_string()).collect();
        log(&trf!(
            "  確認したあとで足りないスケールが増えました ({})。ダウンロードせずに止めます。もう一度押すと、増えたぶんも含めて容量を確かめます。",
            "  More scales are missing than when you confirmed ({}). Stopping without downloading. Press the button again to re-check the size including the added scales.",
            list.join(", ")
        ));
        report(&st, log);
        return st;
    }
    if !need.is_empty() {
        let list: Vec<String> = need.iter().map(|s| s.to_string()).collect();
        log(&trf!("  足りないスケール: {}", "  Missing scales: {}", list.join(", ")));
        let r = zahyou_net::fetch_index(&names_of(&need), index_dir, progress, stop, log);
        if !r.ok {
            let st = survey(index_dir);
            report(&st, log);
            return st;
        }
    } else {
        let idx = &st.index;
        log(&trf!("  OK  {} ファイル / {}", "  OK  {} files / {}", idx.files, human(idx.bytes as f64)));
    }
    log(&sep);
    log(tr("2. 検査", "2. Verification"));
    let st = survey(index_dir);
    report(&st, log);
    if st.ready {
        log(tr("  準備できました。オフライン解析できます。", "  Setup is done. Offline analysis is available."));
    }
    st
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 画角の書き方() {
        assert_eq!(g(4.0), "4");
        assert_eq!(g(2.8), "2.8");
        assert_eq!(g(2000.0), "2000");
        assert_eq!(list_repr(&[5202, 5203]), "[5202, 5203]");
        assert_eq!(list_repr(&[]), "[]");
    }

    #[test]
    fn 了承していない段は落とさない() {
        assert_eq!(need_scales(&[5203, 5202, 5203], &[5203]), vec![5202]);
        assert_eq!(need_scales(&[], &[]), zahyou_net::recommended_scales());
        let dir = std::env::temp_dir().join(format!("zahyou-prepare-allowed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let lines = std::sync::Mutex::new(Vec::<String>::new());
        let log = |s: &str| lines.lock().unwrap().push(s.to_string());
        let fetched = std::sync::atomic::AtomicBool::new(false);
        let prog = |_: u64, _: u64| fetched.store(true, std::sync::atomic::Ordering::Relaxed);
        // 止めのフラグは最初から立てておく(万一ここを通り抜けても、ネットへは出ない)
        let stop = || true;
        // 了承したのは 5203 だけなのに、5202 も足りない
        let st = prepare_all(&dir, &[5202, 5203], Some(&[5203]), &log, &prog, &stop);
        let ls = lines.lock().unwrap().clone();
        assert!(ls.iter().any(|l| l.contains("確認したあとで足りないスケールが増えました (5202)")), "{ls:?}");
        assert!(!ls.iter().any(|l| l.contains("足りないスケール: ")), "ダウンロードしようとした: {ls:?}");
        assert!(!fetched.load(std::sync::atomic::Ordering::Relaxed));
        assert!(!st.ready);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn 無い置き場所() {
        let st = survey(Path::new(r"C:\no\such\dir\zahyou-test"));
        assert!(!st.ready);
        assert!(!st.index.ok);
        assert_eq!(st.notes.len(), 1);
    }

    #[test]
    fn 手元の星図データ() {
        let dir = Path::new(r"C:\AstrometryData");
        if !dir.is_dir() {
            eprintln!("SKIP: C:\\AstrometryData が無い");
            return;
        }
        let st = survey(dir);
        eprintln!("{} ファイル / ready={} / 画角 {:?}", st.index.files, st.ready, st.index.fov);
        assert!(st.index.files > 0);
    }
}

#[cfg(test)]
mod broken_tests {
    use super::*;

    #[test]
    fn 途中の段と壊れたファイル() {
        let dir = std::env::temp_dir().join(format!("zahyou-survey-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // 5206 の 48 タイルのうち 2 つだけ(しかも中身は壊れている)、4107 は 1 本で揃うが中身が壊れている
        std::fs::write(dir.join("index-5206-00.fits"), b"not a fits").unwrap();
        std::fs::write(dir.join("index-5206-01.fits"), vec![b' '; 2880]).unwrap();
        std::fs::write(dir.join("index-4107.fits"), Vec::<u8>::new()).unwrap();
        std::fs::write(dir.join("readme.txt"), b"x").unwrap();
        let st = survey(&dir);
        assert_eq!(st.index.files, 3);
        assert_eq!(st.index.partial.get(&5206), Some(&2));
        assert!(st.index.scales.is_empty(), "壊れたスケールは「そろったスケール」に入れない: {:?}", st.index.scales);
        assert_eq!(st.check.bad.len(), 3);
        assert!(!st.ready);
        assert!(st.notes.iter().any(|n| n.contains("48 ファイル中 2")));
        assert!(st.notes.iter().any(|n| n.contains("中身のおかしいインデックスファイルが 3 個")));
        let lines = std::sync::Mutex::new(Vec::new());
        report(&st, &|l| lines.lock().unwrap().push(l.to_string()));
        assert!(lines.lock().unwrap().iter().any(|l| l.contains("3 / 3 ファイルに問題")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
