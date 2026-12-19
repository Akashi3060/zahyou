//! 星の固有名(IAU が承認した名前)→ 星。
//!
//! 一覧は exe に埋め込む `data/iau-star-names.tsv`(IAU の WGSN(恒星の名前に関するワーキンググループ)の一覧の名前と、SIMBAD の符号・星表番号・座標、
//! ラテン文字の別の綴り)。出典はファイルの先頭。カタカナの書き方は入れていない(出典の利用条件のため)。
//!
//! 表記の揺れは [`normalize`] で正規化してから比べる: 大文字と小文字、全角と半角の英字、ダイアクリティカルマーク(é・ā・ö など)、
//! 空白・ハイフン・アポストロフィ・ピリオド。これでそろわない揺れ(旧い綴り)は、一覧の別の綴りの欄に書いておく。

use std::collections::HashMap;
use std::sync::OnceLock;

/// 埋め込んだ一覧(タブ区切り。`#` で始まる行は説明)
const DATA: &str = include_str!("../data/iau-star-names.tsv");

/// 固有名の付いた星。
#[derive(Clone, Debug, PartialEq)]
pub struct NamedStar {
    /// IAU の名前(ラテン文字。ダイアクリティカルマークなし)
    pub name: &'static str,
    /// IAU の名前の正式な綴り(ダイアクリティカルマークつき。無ければ `name` と同じ)
    pub name_official: &'static str,
    /// 符号・星表番号(バイエル符号・フラムスティード番号と成分、HIP の無い星は WASP-… などの星表番号)
    pub designation: &'static str,
    /// SIMBAD での名前(HIP 番号の無い星を問い合わせるときに使う)
    pub simbad: &'static str,
    /// HIP 番号
    pub hip: Option<u32>,
    /// 赤経・赤緯 [度](ICRS、元期 J2000。SIMBAD の値。固有運動は含まない)
    pub ra: f64,
    pub dec: f64,
}

impl NamedStar {
    /// 座標を問い合わせるときの名前(HIP 番号があれば `HIP n`、無ければ SIMBAD での名前、それも無ければ IAU の名前)。
    pub fn query(&self) -> String {
        match self.hip {
            Some(h) => format!("HIP {h}"),
            None if !self.simbad.is_empty() => self.simbad.to_string(),
            None => self.name.to_string(),
        }
    }

    /// ログに出す説明(例: `Sirius(α CMa A、HIP 32349)`)。
    pub fn describe(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if !self.designation.is_empty() {
            parts.push(self.designation.to_string());
        }
        if let Some(h) = self.hip {
            parts.push(format!("HIP {h}"));
        }
        if parts.is_empty() { self.name_official.to_string() } else { format!("{}({})", self.name_official, parts.join(zahyou_i18n::tr("、", ", "))) }
    }
}

struct Table {
    stars: Vec<NamedStar>,
    /// 正規化した名前 → 星の番号(2 つ以上の星に当たる書き方は、全部の番号)
    keys: HashMap<String, Vec<usize>>,
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| parse(DATA))
}

/// コメント行と空行を除いた、タブで区切った行
fn rows(data: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    data.lines()
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::trim).collect())
}

/// 一覧の行: 名前 / 正式な綴り / 符号・星表番号 / SIMBAD での名前 / HIP / 赤経 / 赤緯 / 別の綴り(| 区切り)
fn parse(data: &'static str) -> Table {
    let mut stars = Vec::new();
    let mut names: Vec<Vec<&'static str>> = Vec::new();
    for f in rows(data) {
        if f.len() < 7 {
            continue;
        }
        let (Ok(ra), Ok(dec)) = (f[5].parse::<f64>(), f[6].parse::<f64>()) else { continue };
        stars.push(NamedStar {
            name: f[0],
            name_official: if f[1].is_empty() { f[0] } else { f[1] },
            designation: f[2],
            simbad: f[3],
            hip: f[4].parse().ok(),
            ra,
            dec,
        });
        let mut n = vec![f[0], f[1]];
        n.extend(f.get(7).map_or("", |a| *a).split('|'));
        names.push(n);
    }
    let mut keys: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, ns) in names.iter().enumerate() {
        for n in ns {
            let k = normalize(n);
            if k.is_empty() {
                continue;
            }
            let v = keys.entry(k).or_default();
            if !v.contains(&i) {
                v.push(i);
            }
        }
    }
    Table { stars, keys }
}

/// 固有名を探す。名前がどれか 1 つの星にだけ当たるときだけ返す(2 つ以上の星に当たる書き方は None)。
pub fn find(name: &str) -> Option<NamedStar> {
    match lookup(name).as_slice() {
        [one] => Some(one.clone()),
        _ => None,
    }
}

/// 固有名を探す(当たる星を全部)。
pub fn lookup(name: &str) -> Vec<NamedStar> {
    let t = table();
    let k = normalize(name);
    t.keys.get(&k).map_or_else(Vec::new, |v| v.iter().map(|&i| t.stars[i].clone()).collect())
}

/// 一覧の星の数。
pub fn len() -> usize {
    table().stars.len()
}

/// 一覧の全部の星(テストと一覧の表示用)。
pub fn all() -> &'static [NamedStar] {
    &table().stars
}

/// 2 つ以上の星に当たる書き方(テスト用)。
pub fn ambiguous_keys() -> Vec<(String, Vec<&'static str>)> {
    let t = table();
    let mut v: Vec<(String, Vec<&'static str>)> = t
        .keys
        .iter()
        .filter(|(_, ix)| ix.len() > 1)
        .map(|(k, ix)| (k.clone(), ix.iter().map(|&i| t.stars[i].name).collect()))
        .collect();
    v.sort();
    v
}

/// ダイアクリティカルマークつきのラテン文字 → マークなし(Latin-1 補助と Latin 拡張 A)
fn fold_latin(c: char) -> Option<&'static str> {
    const TABLE: [(&str, &str); 28] = [
        ("ÀÁÂÃÄÅàáâãäåĀāĂăĄą", "a"),
        ("ÇçĆćĈĉĊċČč", "c"),
        ("ĎďĐđÐð", "d"),
        ("ÈÉÊËèéêëĒēĔĕĖėĘęĚě", "e"),
        ("ĜĝĞğĠġĢģ", "g"),
        ("ĤĥĦħ", "h"),
        ("ÌÍÎÏìíîïĨĩĪīĬĭĮįİı", "i"),
        ("Ĵĵ", "j"),
        ("Ķķĸ", "k"),
        ("ĹĺĻļĽľĿŀŁł", "l"),
        ("ÑñŃńŅņŇňŉŊŋ", "n"),
        ("ÒÓÔÕÖØòóôõöøŌōŎŏŐő", "o"),
        ("ŔŕŖŗŘř", "r"),
        ("ŚśŜŝŞşŠšſ", "s"),
        ("ŢţŤťŦŧ", "t"),
        ("ÙÚÛÜùúûüŨũŪūŬŭŮůŰűŲų", "u"),
        ("Ŵŵ", "w"),
        ("ÝýÿŶŷŸ", "y"),
        ("ŹźŻżŽž", "z"),
        ("Ææ", "ae"),
        ("Œœ", "oe"),
        ("ß", "ss"),
        ("Þþ", "th"),
        ("Ĳĳ", "ij"),
        ("ǎ", "a"),
        ("ǐ", "i"),
        ("ǒ", "o"),
        ("ǔ", "u"),
    ];
    TABLE.iter().find(|(from, _)| from.contains(c)).map(|&(_, to)| to)
}

/// 比べるために名前を正規化する(小文字にし、全角の英字を半角に、ダイアクリティカルマークを外し、空白と区切りの記号を除く)。
pub fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let u = c as u32;
        let c = if (0xFF01..=0xFF5E).contains(&u) { char::from_u32(u - 0xFEE0).unwrap_or(c) } else { c };
        if c.is_whitespace() || ('\u{0300}'..='\u{036F}').contains(&c) {
            continue;
        }
        if let Some(f) = fold_latin(c) {
            out.push_str(f);
            continue;
        }
        match c {
            '-' | '‐' | '‑' | '‒' | '–' | '—' | '―' | '−' | '\'' | '’' | '‘' | '`' | '´' | 'ʻ' | 'ʼ' | 'ʿ' | 'ʾ' | '.' | ','
            | '・' | '_' | '~' | '"' | '“' | '”' | '(' | ')' => {}
            _ => out.extend(c.to_lowercase()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_latin() {
        assert_eq!(normalize("Sirius"), "sirius");
        assert_eq!(normalize("  SIRIUS "), "sirius");
        assert_eq!(normalize("Ｓｉｒｉｕｓ"), "sirius");
        assert_eq!(normalize("Al Na'ir"), normalize("Alnair"));
        assert_eq!(normalize("Al Naʼir"), "alnair");
        assert_eq!(normalize("Mönch"), "monch");
        assert_eq!(normalize("Añañuca"), "ananuca");
        assert_eq!(normalize("Tupã"), "tupa");
        assert_eq!(normalize("ʻAkepa"), "akepa");
        assert_eq!(normalize("Zubenelgenubi"), normalize("Zuben-el-genubi"));
        // 分解した形の結合文字(e + U+0301)
        assert_eq!(normalize("Ae\u{301}"), "ae");
        assert_eq!(normalize("Æ"), "ae");
    }

    #[test]
    fn data_loads() {
        assert!(len() > 400, "{}", len());
        for s in all() {
            assert!(!s.name.is_empty());
            assert!((0.0..360.0).contains(&s.ra) && (-90.0..=90.0).contains(&s.dec), "{}", s.name);
            // IAU の名前は必ずその星だけに当たる
            assert_eq!(lookup(s.name).len(), 1, "{}", s.name);
            assert_eq!(find(s.name).unwrap().name, s.name);
        }
    }
}
