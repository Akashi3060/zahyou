//! 天体名 → 座標(Python の `resolve_target_name`)。
//!
//! 0. 名前が IAU の星の固有名(表記の揺れは正規化して比べる。[`crate::star_names`])なら、HIP 番号
//!    (無ければ SIMBAD での名前)に置き換えて、以下の検索をする。どこでも見つからなければ、固有名の一覧の座標(J2000)を使う
//! 1. ローカルにクロスマッチ表(Gaia DR4、[`crate::gaia_local`])があり、名前が HIP・TYC・UCAC4・SAO・XZ・ZC の星表番号なら、
//!    表で検索する。ネットは使わない(オフラインでも初めての星表番号を検索できる)
//! 2. Sesame(SIMBAD → NED → VizieR の順)で名前を検索する。astropy の `SkyCoord.from_name` と同じ URL と読み方
//! 3. 5″ 以内の星を探し、<b>最も近い星</b>の座標にする。ローカルのクロスマッチ表があればその G 16 等までの Gaia の星、
//!    無いか表に見つからなければ VizieR の Gaia DR3(I/355/gaiadr3。CDS が止まっていれば Harvard のミラー)
//!    (v5 は先頭行を無条件に採用していた。5″ 以内に複数あると別の星を掴む)
//! 4. だめなら Sesame の座標。Sesame もだめなら、以前検索して cache.json に覚えた座標、それも無ければ固有名の一覧の座標
//!
//! 一度検索した名前は覚えるので、次からはオフラインでも使える(クロスマッチ表で検索した星表番号は覚えない。表があればいつでも検索できるため)。

use crate::cache::{self, CachedTarget};
use crate::gaia_local::{self, LocalCatalog};
use crate::http;
use crate::pyfmt::py_quote;
use crate::NetError;
use crate::star_names::{self, NamedStar};
use std::path::Path;
use zahyou_i18n::{tr, trf};
use std::time::Duration;

/// Sesame のミラー(astropy の `sesame_url` と同じ 2 つ。前から順に試す)。
pub const SESAME_URLS: [&str; 2] = [
    "https://cds.unistra.fr/cgi-bin/nph-sesame/",
    "http://vizier.cfa.harvard.edu/viz-bin/nph-sesame/",
];
/// VizieR のミラー。前から順に試し、通信や応答に失敗したら次へ(該当なしは失敗ではない)。
/// 1 つ目は astroquery の既定のミラー(CDS)、2 つ目は CDS が止まっているときの予備(Harvard のミラー。同じ表を持つ)。
/// astroquery は votable を頼むが、こちらは同じ問い合わせを TSV で受ける。
pub const VIZIER_URLS: [&str; 2] = [
    "https://vizier.cds.unistra.fr/viz-bin/asu-tsv",
    "https://vizier.cfa.harvard.edu/viz-bin/asu-tsv",
];
/// Gaia DR3 の表
pub const GAIA_CATALOG: &str = "I/355/gaiadr3";
/// 精密化で探す半径 [″]
pub const GAIA_RADIUS_ARCSEC: f64 = 5.0;

/// Sesame の待ち時間(astropy の remote_timeout の既定 10 秒)
const SESAME_TIMEOUT: Duration = Duration::from_secs(10);
/// VizieR の待ち時間(astroquery の既定 60 秒)
const VIZIER_TIMEOUT: Duration = Duration::from_secs(60);

/// 名前を引いた結果。
#[derive(Clone, Debug, PartialEq)]
pub struct Resolved {
    /// 赤経 [度](ICRS)
    pub ra: f64,
    /// 赤緯 [度](ICRS)
    pub dec: f64,
    /// どこから得た座標か(1 行。ログと画面にそのまま出せる)
    pub note: String,
    /// Sesame が返した座標(オンラインで引けたとき)
    pub sesame: Option<(f64, f64)>,
    /// Gaia で精密化できたとき(クロスマッチ表で検索したときも)、その星の G 等級(表に無ければ None)と候補の数
    pub gaia: Option<(Option<f64>, usize)>,
    /// キャッシュから返したか
    pub from_cache: bool,
    /// ローカルのクロスマッチ表の星を使ったとき、その星。位置の元期は J2017.5
    pub local: Option<gaia_local::LocalStar>,
}

/// Sesame の URL(astropy と同じく `<ミラー>SNV?<quote(name)>`)。
pub fn sesame_url(base: &str, name: &str) -> String {
    format!("{base}SNV?{}", py_quote(name, "/"))
}

/// Sesame の応答から座標を読む(astropy の `_parse_response`: `%J` で始まる ICRS J2000 の行)。
///
/// astropy と同じく、赤経は [0, 360) に入れ、赤緯が ±90° を超えるものは読めないものとする。
pub fn parse_sesame(text: &str) -> Option<(f64, f64)> {
    let (ra, dec) = parse_sesame_raw(text)?;
    if !(-90.0..=90.0).contains(&dec) || !ra.is_finite() {
        return None;
    }
    Some((ra.rem_euclid(360.0), dec))
}

fn parse_sesame_raw(text: &str) -> Option<(f64, f64)> {
    // 正規表現 %J\s*([0-9\.]+)\s*([\+\-\.0-9]+) の最初の一致
    let mut from = 0;
    while let Some(i) = text[from..].find("%J") {
        let start = from + i + 2;
        let rest = &text[start..];
        let t = rest.trim_start();
        let ra_len = t.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(t.len());
        if ra_len > 0 {
            let after = t[ra_len..].trim_start();
            let dec_len = after
                .find(|c: char| !(c.is_ascii_digit() || matches!(c, '+' | '-' | '.')))
                .unwrap_or(after.len());
            if dec_len > 0 {
                let ra = t[..ra_len].parse::<f64>().ok()?;
                let dec = after[..dec_len].parse::<f64>().ok()?;
                return Some((ra, dec));
            }
            if ra_len >= 2 {
                // 正規表現の後戻りと同じ: 赤経の最後の 1 文字が赤緯になる
                let ra = t[..ra_len - 1].parse::<f64>().ok()?;
                let dec = t[ra_len - 1..ra_len].parse::<f64>().ok()?;
                return Some((ra, dec));
            }
        }
        from = start;
    }
    None
}

/// Sesame で名前を引く(ミラーを前から順に試す。通信に失敗したら次へ。見つからなければそこで終わり)。
pub fn sesame_lookup(name: &str, bases: &[&str]) -> Result<(f64, f64), String> {
    let agent = http::agent(SESAME_TIMEOUT, true);
    let mut errors = Vec::new();
    for base in bases {
        let url = sesame_url(base, name);
        match agent.get(&url).call() {
            Ok(mut resp) => {
                let text = http::read_text(&mut resp, 1 << 20)?;
                return parse_sesame(&text)
                    .ok_or_else(|| format!("Unable to find coordinates for name '{name}' using {url}"));
            }
            Err(e) => errors.push(format!("{url}: {}", http::describe(&e))),
        }
    }
    Err(trf!("Sesame に届きませんでした: {}", "Could not reach Sesame: {}", errors.join(" / ")))
}

/// ICRS → FK5(J2000)。astroquery の query_region は既定で中心を FK5 に直して送るので、それに合わせる。
/// 行列は astropy の `_icrs_to_fk5_matrix`(USNO circular 179 の B 行列)= Rx(-η0)·Ry(ξ0)·Rz(dα0)。
pub fn icrs_to_fk5_j2000(ra: f64, dec: f64) -> (f64, f64) {
    // 軸まわりの回転(astropy の rotation_matrix と同じ向き)
    fn rot(deg: f64, axis: usize) -> [[f64; 3]; 3] {
        let (s, c) = deg.to_radians().sin_cos();
        let mut r = [[0.0; 3]; 3];
        let (a1, a2) = ((axis + 1) % 3, (axis + 2) % 3);
        r[axis][axis] = 1.0;
        r[a1][a1] = c;
        r[a1][a2] = s;
        r[a2][a1] = -s;
        r[a2][a2] = c;
        r
    }
    fn mul(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
        let mut r = [[0.0; 3]; 3];
        for (i, row) in r.iter_mut().enumerate() {
            for (j, x) in row.iter_mut().enumerate() {
                *x = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
            }
        }
        r
    }
    let eta0 = -19.9 / 3_600_000.0;
    let xi0 = 9.1 / 3_600_000.0;
    let da0 = -22.9 / 3_600_000.0;
    let m = mul(&mul(&rot(-eta0, 0), &rot(xi0, 1)), &rot(da0, 2));
    let (l, b) = (ra.to_radians(), dec.to_radians());
    let v = [b.cos() * l.cos(), b.cos() * l.sin(), b.sin()];
    let w: Vec<f64> = m.iter().map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2]).collect();
    let lon = w[1].atan2(w[0]).to_degrees().rem_euclid(360.0);
    let lat = w[2].atan2(w[0].hypot(w[1])).to_degrees();
    (lon, lat)
}

/// VizieR へ送る本文(astroquery の `Vizier(catalog=..., columns=[RA_ICRS, DE_ICRS, Gmag])`、
/// ROW_LIMIT=50、`query_region(radius=5″)` が作るものと同じ)。`ra`・`dec` は ICRS [度]。
pub fn vizier_query_body(ra: f64, dec: f64) -> String {
    // 中心は FK5(J2000)で送る(astroquery の既定 frame='fk5')。赤経は [0, 360)
    let (ra, dec) = icrs_to_fk5_j2000(ra, dec);
    [
        format!("-source={GAIA_CATALOG}"),
        "-out.max=50".into(),
        "-out=RA_ICRS,DE_ICRS,Gmag".into(),
        format!("-c={ra:.8}{dec:+.8}"),
        format!("-c.rs={}", crate::pyfmt::py_float_repr(GAIA_RADIUS_ARCSEC)),
        "-out.meta=huUD".into(),
        "-out.form=mini".into(),
        "-oc.form=d".into(),
    ]
    .join("\n")
}

/// Gaia DR3 の 1 行。
#[derive(Clone, Debug, PartialEq)]
pub struct GaiaRow {
    pub ra: f64,
    pub dec: f64,
    pub gmag: Option<f64>,
}

/// VizieR の TSV から RA_ICRS / DE_ICRS / Gmag の行を読む。
///
/// 形: `#` で始まる注記 → 列名の行 → 単位の行 → `---` の行 → データの行 → 空行。
pub fn parse_vizier_tsv(text: &str) -> Result<Vec<GaiaRow>, String> {
    let lines: Vec<&str> = text.lines().collect();
    let Some(hi) = lines.iter().position(|l| {
        !l.starts_with('#') && l.split('\t').any(|c| c.trim() == "RA_ICRS") && l.split('\t').any(|c| c.trim() == "DE_ICRS")
    }) else {
        // 表が無い = 該当なし
        return Ok(Vec::new());
    };
    let cols: Vec<&str> = lines[hi].split('\t').map(|c| c.trim()).collect();
    let col = |name: &str| cols.iter().position(|c| *c == name);
    let (ira, idec, ig) = (col("RA_ICRS"), col("DE_ICRS"), col("Gmag"));
    let (Some(ira), Some(idec)) = (ira, idec) else {
        return Err(tr("VizieR の表に RA_ICRS / DE_ICRS がありません", "The VizieR table has no RA_ICRS / DE_ICRS").into());
    };
    let Some(dash) = lines[hi..].iter().position(|l| !l.is_empty() && l.chars().all(|c| c == '-' || c == '\t')) else {
        return Ok(Vec::new());
    };
    let mut rows = Vec::new();
    for l in &lines[hi + dash + 1..] {
        if l.trim().is_empty() || l.starts_with('#') {
            break;
        }
        let f: Vec<&str> = l.split('\t').map(|c| c.trim()).collect();
        let num = |i: usize| f.get(i).and_then(|s| s.parse::<f64>().ok());
        let (Some(ra), Some(dec)) = (num(ira), num(idec)) else {
            return Err(trf!("VizieR の行を読めません: {}", "Cannot read a VizieR row: {}", http::brief(l)));
        };
        rows.push(GaiaRow { ra, dec, gmag: ig.and_then(num) });
    }
    Ok(rows)
}

/// 2 点の角距離 [度](astropy の `separation` と同じ Vincenty の式)。
pub fn separation_deg(ra1: f64, dec1: f64, ra2: f64, dec2: f64) -> f64 {
    let (l1, b1, l2, b2) = (ra1.to_radians(), dec1.to_radians(), ra2.to_radians(), dec2.to_radians());
    let dl = l2 - l1;
    let (sdl, cdl) = dl.sin_cos();
    let (s1, c1) = b1.sin_cos();
    let (s2, c2) = b2.sin_cos();
    let num1 = c2 * sdl;
    let num2 = c1 * s2 - s1 * c2 * cdl;
    let den = s1 * s2 + c1 * c2 * cdl;
    num1.hypot(num2).atan2(den).to_degrees()
}

/// Gaia DR3 で 5″ 以内の星を探す。(最も近い星, 候補の数)。該当が無ければ None。
pub fn gaia_nearest(ra: f64, dec: f64, url: &str) -> Result<Option<(GaiaRow, usize)>, String> {
    let agent = http::agent(VIZIER_TIMEOUT, true);
    let mut resp = agent
        .post(url)
        .content_type("application/x-www-form-urlencoded")
        .send(vizier_query_body(ra, dec).as_bytes())
        .map_err(|e| http::describe(&e))?;
    let text = http::read_text(&mut resp, 8 << 20)?;
    // VizieR の TSV は必ず「#」の注記で始まる。そうでない応答(止まっているときの案内の HTML など)は失敗とする
    if !text.trim_start().starts_with('#') {
        return Err(tr("VizieR の応答ではありません", "Not a VizieR response").into());
    }
    let rows = parse_vizier_tsv(&text)?;
    let n = rows.len();
    let best = rows.into_iter().fold(None::<(GaiaRow, f64)>, |best, r| {
        let d = separation_deg(ra, dec, r.ra, r.dec);
        match best {
            // 同じ距離なら先の行(numpy の argmin と同じ)
            Some((b, bd)) if bd <= d => Some((b, bd)),
            _ => Some((r, d)),
        }
    });
    Ok(best.map(|(r, _)| (r, n)))
}

/// [`gaia_nearest`] を `urls` の順に試す。通信や応答に失敗したら次へ。2 つ目以降で答えが得られたら、そのことを `log` に書く。
pub fn gaia_nearest_any(ra: f64, dec: f64, urls: &[&str], log: &dyn Fn(&str)) -> Result<Option<(GaiaRow, usize)>, String> {
    let mut errors = Vec::new();
    for url in urls {
        match gaia_nearest(ra, dec, url) {
            Ok(r) => {
                if !errors.is_empty() {
                    log(&trf!(
                        "  - VizieR の予備のミラー {url} を使いました ({})",
                        "  - Used the backup VizieR mirror {url} ({})",
                        errors.join(" / ")
                    ));
                }
                return Ok(r);
            }
            Err(e) => errors.push(format!("{url}: {e}")),
        }
    }
    if errors.is_empty() {
        return Err(tr("VizieR のミラーがありません", "No VizieR mirror is available").into());
    }
    Err(errors.join(" / "))
}

/// 天体名 → (RA, Dec, 説明)。オンラインで引き、結果を既定の cache.json に覚える(設計書 4.4 の API)。
pub fn resolve_target_name(name: &str) -> Result<(f64, f64, String), String> {
    let r = resolve_target(name, true, &cache::cache_path(), &|_| {})?;
    Ok((r.ra, r.dec, r.note))
}

/// 天体名 → 座標(Python の `resolve_target_name(name, online)` と同じ流れ)。クロスマッチ表は使わない。
///
/// `online` が偽なら cache.json だけを見る。`log` には Python 版と同じ文言で経過を書く。
pub fn resolve_target(name: &str, online: bool, cache_file: &Path, log: &dyn Fn(&str)) -> Result<Resolved, String> {
    resolve_target_with(name, online, cache_file, None, &SESAME_URLS, &VIZIER_URLS, log)
}

/// [`resolve_target`] に、ローカルのクロスマッチ表のパスを渡せるもの。`local` のファイルが無ければ [`resolve_target`] と同じ。
///
/// `stop` が真になったら、応答を待っている途中でもやめて Err を返す。
pub fn resolve_target_local(
    name: &str,
    online: bool,
    cache_file: &Path,
    local: Option<&Path>,
    log: &dyn Fn(&str),
    stop: &dyn Fn() -> bool,
) -> Result<Resolved, String> {
    resolve_target_stoppable(name, online, cache_file, local, &SESAME_URLS, &VIZIER_URLS, log, stop)
}

/// ローカルのクロスマッチ表を開く。ファイルが無ければ黙って None、壊れていればログに書いて None。
fn open_local(local: Option<&Path>, log: &dyn Fn(&str)) -> Option<LocalCatalog> {
    let p = local?;
    if !p.is_file() {
        return None;
    }
    match LocalCatalog::open(p) {
        Ok(c) => Some(c),
        Err(e) => {
            log(&trf!("  - ローカルのクロスマッチ表は使えません ({e})", "  - The local crossmatch table cannot be used ({e})"));
            None
        }
    }
}

/// [`resolve_target_local`] で問い合わせ先を指定できるもの(テスト用)。
pub fn resolve_target_with(
    name: &str,
    online: bool,
    cache_file: &Path,
    local: Option<&Path>,
    sesame: &[&str],
    vizier: &[&str],
    log: &dyn Fn(&str),
) -> Result<Resolved, String> {
    resolve_target_stoppable(name, online, cache_file, local, sesame, vizier, log, &|| false)
}

#[allow(clippy::too_many_arguments)]
fn resolve_target_stoppable(
    name: &str,
    online: bool,
    cache_file: &Path,
    local: Option<&Path>,
    sesame: &[&str],
    vizier: &[&str],
    log: &dyn Fn(&str),
    stop: &dyn Fn() -> bool,
) -> Result<Resolved, String> {
    let stopped = || tr("中止しました", "Stopped").to_string();
    let owned = |urls: &[&str]| -> Vec<String> { urls.iter().map(|s| s.to_string()).collect() };
    let cached = || cache::lookup_target(&cache::load_cache_at(cache_file), name);
    let from_cache = |hit: CachedTarget| Resolved {
        ra: hit.ra,
        dec: hit.dec,
        note: tr("以前調べた座標", "Previously looked-up coordinates").into(),
        sesame: None,
        gaia: None,
        from_cache: true,
        local: None,
    };
    // IAU の星の固有名なら、HIP 番号(無ければ SIMBAD での名前)で検索する。覚えるときの名前は入力のまま
    let named = star_names::find(name);
    let query = match &named {
        Some(st) => {
            log(&trf!(
                "\n'{name}' は IAU の星の固有名 {} です。{} で検索します。",
                "\n'{name}' is an IAU proper name of the star {}. Searching for {}.",
                st.describe(),
                st.query()
            ));
            st.query()
        }
        None => name.to_string(),
    };
    let mut cat = open_local(local, log);
    if let (Some(c), Some(cn)) = (cat.as_mut(), gaia_local::parse_cat_name(&query)) {
        match c.lookup(cn) {
            Ok(Some(s)) => {
                let what = match s.source {
                    gaia_local::PosSource::GaiaDr4 => "Gaia DR4".to_string(),
                    gaia_local::PosSource::GaiaDr3 => {
                        tr("DR4 に無い星。Gaia DR3 の位置", "Star not in DR4. Gaia DR3 position").to_string()
                    }
                    other => trf!(
                        "Gaia と対応付けられなかった星。{} の位置",
                        "Star not matched to Gaia. {} position",
                        other.label()
                    ),
                };
                let mag = s.mag.map_or(String::new(), |m| format!(", {}={m:.2}", s.source.mag_label()));
                log(&trf!(
                    "\n'{query}' をローカルのクロスマッチ表で検索しました。",
                    "\nSearched for '{query}' in the local crossmatch table."
                ));
                log(&trf!(
                    "  - {cn}: RA={:.6}° Dec={:.6}° ({what}{mag}, 元期 J{:.1})",
                    "  - {cn}: RA={:.6}° Dec={:.6}° ({what}{mag}, epoch J{:.1})",
                    s.ra,
                    s.dec,
                    c.epoch
                ));
                return Ok(Resolved {
                    ra: s.ra,
                    dec: s.dec,
                    note: trf!("ローカルのクロスマッチ表 ({what}{mag})", "Local crossmatch table ({what}{mag})"),
                    sesame: None,
                    gaia: s.source.is_gaia().then_some((s.mag, 1)),
                    from_cache: false,
                    local: Some(s),
                });
            }
            Ok(None) => {
                if c.no_position(cn).unwrap_or(false) {
                    log(&trf!(
                        "  - {cn} は星表に番号だけがあり、位置のデータがありません (削除された番号や空のレコード)",
                        "  - {cn} has only a number in the catalog and no position data (a deleted number or an empty record)"
                    ));
                } else {
                    log(&trf!(
                        "  - {cn} はローカルのクロスマッチ表にありません (その番号の星は星表にありません)",
                        "  - {cn} is not in the local crossmatch table (the catalog has no star with that number)"
                    ));
                }
            }
            Err(e) => log(&trf!("  - ローカルのクロスマッチ表を読めません ({e})", "  - Cannot read the local crossmatch table ({e})")),
        }
    }
    if !online {
        return match cached() {
            Some(hit) => {
                log(&trf!(
                    "  (オフライン) 以前調べた座標を再利用します: {name}",
                    "  (Offline) Reusing the previously looked-up coordinates: {name}"
                ));
                Ok(from_cache(hit))
            }
            None => match &named {
                Some(st) => Ok(from_star_list(st, cat.as_mut(), log)),
                None => {
                    let msg = trf!(
                        "オフラインでは '{name}' を座標に変換できません。赤経赤緯を直接入力してください。",
                        "Cannot convert '{name}' to coordinates while offline. Enter RA and Dec directly."
                    );
                    log(&format!("  ❌ {msg}"));
                    Err(msg)
                }
            },
        };
    }

    log(&trf!("\n'{query}' の座標を調べています...", "\nLooking up the coordinates of '{query}'..."));
    let (q, urls) = (query.clone(), owned(sesame));
    let found = http::run_stoppable(stop, move |_| sesame_lookup(&q, &urls.iter().map(|s| s.as_str()).collect::<Vec<_>>()));
    let (sra, sdec) = match found {
        Ok(c) => c,
        Err(NetError::Cancelled) => return Err(stopped()),
        Err(NetError::Failed(e)) => {
            log(&trf!("  ❌ 名前を解決できませんでした: {e}", "  ❌ Could not resolve the name: {e}"));
            return match cached() {
                Some(hit) => {
                    log(tr("  → 以前調べた座標を使います。", "  → Using the previously looked-up coordinates."));
                    Ok(from_cache(hit))
                }
                None => match &named {
                    Some(st) => Ok(from_star_list(st, cat.as_mut(), log)),
                    None => Err(trf!("名前を解決できませんでした: {e}", "Could not resolve the name: {e}")),
                },
            };
        }
    };
    log(&trf!("  - 名前解決 (SIMBAD/Sesame): {}", "  - Name resolved (SIMBAD/Sesame): {}", hmsdms(sra, sdec)));

    let mut out = Resolved {
        ra: sra,
        dec: sdec,
        note: tr("SIMBAD/Sesame の座標", "SIMBAD/Sesame coordinates").into(),
        sesame: Some((sra, sdec)),
        gaia: None,
        from_cache: false,
        local: None,
    };
    // ローカルのクロスマッチ表があれば、その Gaia の星で精密化する(見つからなければ VizieR の DR3 へ。表の Gaia の星は G 16 等までそろっている)
    if let Some(c) = cat.as_mut() {
        match c.nearest(sra, sdec, GAIA_RADIUS_ARCSEC) {
            Ok(Some((s, n))) if s.source.is_gaia() => {
                let extra = match s.mag {
                    Some(g) => trf!(
                        " (G={g:.2}, 候補 {n} 個中で最も近い星)",
                        " (G={g:.2}, nearest of {n} candidates)"
                    ),
                    None => trf!(" (候補 {n} 個中で最も近い星)", " (nearest of {n} candidates)"),
                };
                let what = s.source.label();
                log(&trf!(
                    "  - {what} で精密化 (ローカルのクロスマッチ表): RA={:.6}° Dec={:.6}°{extra}",
                    "  - Refined with {what} (local crossmatch table): RA={:.6}° Dec={:.6}°{extra}",
                    s.ra,
                    s.dec
                ));
                out.ra = s.ra;
                out.dec = s.dec;
                out.gaia = Some((s.mag, n));
                out.note = trf!(
                    "{what} で精密化 (ローカルのクロスマッチ表){extra}",
                    "Refined with {what} (local crossmatch table){extra}"
                );
                out.local = Some(s);
            }
            Ok(_) => log(tr(
                "  - ローカルのクロスマッチ表の 5″ 以内に G 16 等までの Gaia の星はありません。VizieR の Gaia DR3 を見ます。",
                "  - No Gaia star up to G 16 within 5″ in the local crossmatch table. Checking Gaia DR3 on VizieR.",
            )),
            Err(e) => log(&trf!(
                "  - ローカルのクロスマッチ表を読めません ({e})。VizieR の Gaia DR3 を見ます。",
                "  - Cannot read the local crossmatch table ({e}). Checking Gaia DR3 on VizieR."
            )),
        }
    }
    let dr3 = if out.local.is_some() {
        Ok(None)
    } else {
        let urls = owned(vizier);
        let got = http::run_stoppable(stop, move |_| {
            // ログの関数はほかのスレッドへ渡せないので、行をためて返す
            let lines = std::cell::RefCell::new(Vec::new());
            let r = gaia_nearest_any(sra, sdec, &urls.iter().map(|s| s.as_str()).collect::<Vec<_>>(), &|l| lines.borrow_mut().push(l.to_string()));
            Ok((r, lines.into_inner()))
        });
        match got {
            Ok((r, lines)) => {
                lines.iter().for_each(|l| log(l));
                r
            }
            Err(NetError::Cancelled) => return Err(stopped()),
            Err(NetError::Failed(e)) => Err(e),
        }
    };
    match dr3 {
        Ok(Some((row, n))) => {
            out.ra = row.ra;
            out.dec = row.dec;
            out.gaia = Some((row.gmag, n));
            let extra = match row.gmag {
                Some(g) => trf!(" (G={g:.2}, 候補 {n} 個中で最も近い星)", " (G={g:.2}, nearest of {n} candidates)"),
                None => String::new(),
            };
            log(&trf!(
                "  - Gaia DR3 で精密化: RA={:.6}° Dec={:.6}°{extra}",
                "  - Refined with Gaia DR3: RA={:.6}° Dec={:.6}°{extra}",
                row.ra,
                row.dec
            ));
            out.note = trf!("Gaia DR3 で精密化{extra}", "Refined with Gaia DR3{extra}");
        }
        Ok(None) => {}
        Err(e) => {
            log(&trf!(
                "  - Gaia DR3 の照合はできませんでした ({e})。SIMBAD の座標を使います。",
                "  - Could not match against Gaia DR3 ({e}). Using the SIMBAD coordinates."
            ));
        }
    }
    if let Err(e) = cache::remember_target_at(cache_file, name, out.ra, out.dec) {
        log(&trf!("  - 座標を覚えられませんでした ({e})", "  - Could not save the coordinates ({e})"));
    }
    Ok(out)
}

/// 固有名の一覧の座標(J2000)を使う。ローカルのクロスマッチ表があれば、その 5″ 以内の Gaia の星で精密化する。覚えない
/// (一覧はいつでも引けるため)。
fn from_star_list(st: &NamedStar, cat: Option<&mut LocalCatalog>, log: &dyn Fn(&str)) -> Resolved {
    log(&trf!(
        "  → IAU の星の固有名の一覧の座標を使います: {} (J2000)",
        "  → Using the coordinates from the IAU list of star proper names: {} (J2000)",
        hmsdms(st.ra, st.dec)
    ));
    let mut out = Resolved {
        ra: st.ra,
        dec: st.dec,
        note: tr("IAU の星の固有名の一覧の座標 (J2000)", "Coordinates from the IAU list of star proper names (J2000)").into(),
        sesame: None,
        gaia: None,
        from_cache: false,
        local: None,
    };
    if let Some(c) = cat
        && let Ok(Some((s, n))) = c.nearest(st.ra, st.dec, GAIA_RADIUS_ARCSEC)
        && s.source.is_gaia()
    {
        let what = s.source.label();
        log(&trf!(
            "  - {what} で精密化 (ローカルのクロスマッチ表): RA={:.6}° Dec={:.6}°",
            "  - Refined with {what} (local crossmatch table): RA={:.6}° Dec={:.6}°",
            s.ra,
            s.dec
        ));
        out.ra = s.ra;
        out.dec = s.dec;
        out.gaia = Some((s.mag, n));
        out.note = trf!(
            "IAU の星の固有名の一覧の座標を {what} で精密化 (ローカルのクロスマッチ表)",
            "IAU proper-name list coordinates refined with {what} (local crossmatch table)"
        );
        out.local = Some(s);
    }
    out
}

/// astropy の `to_string('hmsdms', precision=3)` に近い表示(ログ用)。
fn hmsdms(ra: f64, dec: f64) -> String {
    let h = ra.rem_euclid(360.0) / 15.0;
    let total = (h * 3600.0 * 1000.0).round() as i64; // ミリ秒単位
    let (hh, mm, ss) = (total / 3_600_000, total / 60_000 % 60, (total % 60_000) as f64 / 1000.0);
    let sign = if dec < 0.0 { '-' } else { '+' };
    let t = (dec.abs() * 3600.0 * 1000.0).round() as i64;
    let (dd, dm, ds) = (t / 3_600_000, t / 60_000 % 60, (t % 60_000) as f64 / 1000.0);
    format!("{hh:02}h{mm:02}m{ss:06.3}s {sign}{dd:02}d{dm:02}m{ds:06.3}s")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sesame_parse() {
        let t = "# x\n%J 061.911993600 +41.986275900 = 04:07:38.87 +41:59:10.5\n";
        assert_eq!(parse_sesame(t), Some((61.9119936, 41.9862759)));
        assert_eq!(parse_sesame("#!Nothing found"), None);
    }

    #[test]
    fn sep_small() {
        let d = separation_deg(10.0, 20.0, 10.0, 20.0 + 1.0 / 3600.0) * 3600.0;
        assert!((d - 1.0).abs() < 1e-9);
    }
}
