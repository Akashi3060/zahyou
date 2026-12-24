//! ローカルのクロスマッチ表(Gaia DR4。G ≤ 16 の星の全部と、HIP・TYC・UCAC4・SAO・XZ・ZC の全番号)で星を検索する。
//!
//! - HIP・TYC・UCAC4・SAO・XZ・ZC の星表番号 → 星の位置。ネットにつながっていなくても、初めての星表番号を検索できる
//! - 位置 → 5″ 以内でいちばん近い G ≤ 16 の Gaia の星(Sesame で得た座標を Gaia の星で精密化する。VizieR の代わり)
//!
//! 表はインデックスファイルと同じフォルダーの [`FILE_NAME`]。形式はリポジトリの `tools/gaia-dr4/zgaia.py` の説明と
//! `docs/gaia-dr4-local.md`。読むたびにファイルを開き、必要な所だけを読む(全体をメモリに読まない)。
//! 位置の元期は J2017.5(DR4 の全天体の元期)。固有運動で位置を換算するのは呼ぶ側の仕事。
//! 星の位置は Gaia DR4 のもの。DR4 に無い星は Gaia DR3 の位置、Gaia と対応付けられなかった星は元の星表の位置([`PosSource`])。

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use zahyou_i18n::{tr, trf};

/// 表のファイル名(インデックスファイルの置き場所に置く)。
pub const FILE_NAME: &str = "gaia-dr4-g16.zgaia";
const MAGIC: &[u8; 8] = b"ZGAIADR4";
const VERSION: u32 = 3;
const HEADER: usize = 4096;
const N_SECTIONS: usize = 18;
const NONE: u32 = u32::MAX;
/// sao_idx・xz_idx・zc_idx: 星表に番号はあるが、位置のデータがどこにも無い(削除・空のレコードなど)
const EMPTY: u32 = u32::MAX - 1;
const PM_NONE: i16 = i16::MIN;
const G_NONE: u16 = 0x7FFF;
/// gmag には 等級 + MAG_OFFSET を mmag で入れてある(-2 等まで入るように)。
const MAG_OFFSET: f64 = 2.0;
/// gmag の最上位ビット: 位置が Gaia DR4 のものではない(出典は alt_idx・alt_src に載っている)
const NOT_DR4: u16 = 0x8000;
const BAND_DEG: f64 = 0.2;
/// UCAC4 のゾーンの数
const UCAC_ZONES: u32 = 900;

#[derive(Clone, Copy, Debug)]
enum Sec {
    BandFirstCell = 0,
    CellStart,
    Ra,
    Dec,
    Pmra,
    Pmdec,
    Gmag,
    AltIdx,
    AltSrc,
    HipIdx,
    TycKey,
    TycIdx,
    UcacZoneStart,
    UcacIdx,
    SaoIdx,
    XzIdx,
    ZcIdx,
    Notice,
}

/// 星の位置の出典。DR4 でないものは、元の位置を固有運動で J2017.5 に換算してある(固有運動の無い星はそのまま)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PosSource {
    /// Gaia DR4
    GaiaDr4,
    /// Gaia DR3(DR4 に無い星)
    GaiaDr3,
    /// Hipparcos の 2007 年版(van Leeuwen 2007。Gaia と対応付けられなかった HIP)
    Hipparcos2007,
    /// Hipparcos の 1997 年版(2007 年版に無い HIP と、Tycho-2 の補遺 1 の Hipparcos の値)
    Hipparcos1997,
    /// Tycho-2(TDSC を含む)
    Tycho2,
    /// Tycho-1(Tycho-2 の補遺の Tycho-1 の値を含む)
    Tycho1,
    /// UCAC4
    Ucac4,
    /// XZ80Q(XZ・ZC の星。VizieR の I/291 の位置)
    Xz80q,
    /// SAO
    Sao,
    /// SIMBAD(Tycho の星表に無く SIMBAD にだけある TYC の名前で、Gaia の星を決められなかったもの)
    Simbad,
    /// XZ80N(前のバージョンの表で、XZ80Q で黄道から離れているので削除された XZ の星。今の表では使っていない)
    Xz80n,
    /// XZ80P(XZ80Q で黄道から離れているので削除された XZ の星)
    Xz80p,
    /// ZC の原本(Robertson 1940。XZ に無い ZC の星で、Gaia の星を決められなかったもの)
    Zc,
}

impl PosSource {
    /// 表の alt_src の番号から(0 = Gaia DR4)。
    fn from_code(c: u8) -> Option<Self> {
        Some(match c {
            0 => PosSource::GaiaDr4,
            1 => PosSource::GaiaDr3,
            2 => PosSource::Hipparcos2007,
            3 => PosSource::Hipparcos1997,
            4 => PosSource::Tycho2,
            5 => PosSource::Tycho1,
            6 => PosSource::Ucac4,
            7 => PosSource::Xz80q,
            8 => PosSource::Sao,
            9 => PosSource::Simbad,
            10 => PosSource::Xz80n,
            11 => PosSource::Xz80p,
            12 => PosSource::Zc,
            _ => return None,
        })
    }

    /// Gaia の位置か(DR4 か DR3)。
    pub fn is_gaia(self) -> bool {
        matches!(self, PosSource::GaiaDr4 | PosSource::GaiaDr3)
    }

    /// 画面に出す名前。
    pub fn label(self) -> &'static str {
        match self {
            PosSource::GaiaDr4 => "Gaia DR4",
            PosSource::GaiaDr3 => "Gaia DR3",
            PosSource::Hipparcos2007 => tr("Hipparcos(2007 年版)", "Hipparcos (2007 edition)"),
            PosSource::Hipparcos1997 => tr("Hipparcos(1997 年版)", "Hipparcos (1997 edition)"),
            PosSource::Tycho2 => "Tycho-2",
            PosSource::Tycho1 => "Tycho-1",
            PosSource::Ucac4 => "UCAC4",
            PosSource::Xz80q => "XZ80Q",
            PosSource::Sao => "SAO",
            PosSource::Simbad => "SIMBAD",
            PosSource::Xz80n => "XZ80N",
            PosSource::Xz80p => "XZ80P",
            PosSource::Zc => "ZC",
        }
    }

    /// 等級の種類(Gaia は G、Hipparcos は Hp、Tycho は VT、UCAC4 はモデルフィット等級 magm、XZ80Q・XZ80N・XZ80P・SAO は V、
    /// ZC の原本の等級は mag。SIMBAD の位置の星には等級が無い)。
    pub fn mag_label(self) -> &'static str {
        match self {
            PosSource::GaiaDr4 | PosSource::GaiaDr3 => "G",
            PosSource::Hipparcos2007 | PosSource::Hipparcos1997 => "Hp",
            PosSource::Tycho2 | PosSource::Tycho1 => "VT",
            PosSource::Ucac4 => "magm",
            PosSource::Xz80q | PosSource::Xz80n | PosSource::Xz80p | PosSource::Sao => "V",
            PosSource::Zc | PosSource::Simbad => "mag",
        }
    }
}

/// 表の 1 つの星。
#[derive(Clone, Debug, PartialEq)]
pub struct LocalStar {
    /// 赤経 [度](ICRS、元期 [`LocalCatalog::epoch`])
    pub ra: f64,
    /// 赤緯 [度]
    pub dec: f64,
    /// 固有運動 (赤経方向 × cosδ, 赤緯方向) [mas/年]。分からなければ None
    pub pm: Option<(f64, f64)>,
    /// 等級。種類は [`PosSource::mag_label`](Gaia の星なら G)
    pub mag: Option<f64>,
    /// 位置の出典
    pub source: PosSource,
    /// 表の中の番号
    pub index: u32,
}

/// 星表番号の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatName {
    Hip(u32),
    /// (tyc1, tyc2, tyc3)。tyc3 は Tycho の星表では 1〜4 だが、SIMBAD には 0・5・7 の名前もある
    Tyc(u32, u32, u32),
    /// (ゾーン, ゾーンの中の番号)
    Ucac4(u32, u32),
    Sao(u32),
    /// XZ80Q
    Xz(u32),
    /// Robertson の黄道帯星表
    Zc(u32),
}

impl std::fmt::Display for CatName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CatName::Hip(n) => write!(f, "HIP {n}"),
            CatName::Tyc(a, b, c) => write!(f, "TYC {a}-{b}-{c}"),
            CatName::Ucac4(z, n) => write!(f, "UCAC4 {z:03}-{n:06}"),
            CatName::Sao(n) => write!(f, "SAO {n}"),
            CatName::Xz(n) => write!(f, "XZ {n}"),
            CatName::Zc(n) => write!(f, "ZC {n}"),
        }
    }
}

/// 「HIP 12345」「TYC 1234-567-1」「UCAC4 660-021020」「SAO 98765」「XZ 12345」「ZC 1234」の形の星表番号を読む。
/// それ以外は None。
///
/// 大文字・小文字は問わない。区切りは空白・`-`・`_`・`:` のどれでもよい。TYC の 3 つ目の番号を省くと 1。
/// UCAC4 は区切りなしの 9 桁(`UCAC4 660021020`)も受ける。
/// Occult の月の掩蔽の予報に出る、1 文字の記号と番号の形(`R1234` = ZC、`S98765` = SAO、`X12345` = XZ)も受ける。
pub fn parse_cat_name(name: &str) -> Option<CatName> {
    let s = name.trim().to_ascii_uppercase();
    let (kind, rest) =
        [("U", "UCAC4"), ("H", "HIP"), ("T", "TYC"), ("S", "SAO"), ("X", "XZ"), ("Z", "ZC"), ("Z", "R"), ("S", "S"), ("X", "X")]
            .into_iter()
            .find_map(|(k, p)| s.strip_prefix(p).map(|r| (k, r)))?;
    let is_sep = |c: char| c.is_whitespace() || matches!(c, '-' | '_' | ':');
    let rest = rest.trim_start_matches(is_sep);
    if rest.is_empty() || !rest.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    // 数字の並びと区切りだけでできていること
    if !rest.chars().all(|c| c.is_ascii_digit() || is_sep(c)) {
        return None;
    }
    let nums: Vec<&str> = rest.split(is_sep).filter(|t| !t.is_empty()).collect();
    let num = |t: &str| t.parse::<u32>().ok();
    match kind {
        "H" | "S" | "X" | "Z" => {
            let n = match nums.as_slice() {
                [n] => num(n).filter(|&n| n > 0)?,
                _ => return None,
            };
            Some(match kind {
                "H" => CatName::Hip(n),
                "S" => CatName::Sao(n),
                "X" => CatName::Xz(n),
                _ => CatName::Zc(n),
            })
        }
        "T" => {
            let (a, b, c) = match nums.as_slice() {
                [a, b] => (num(a)?, num(b)?, 1),
                [a, b, c] => (num(a)?, num(b)?, num(c)?),
                _ => return None,
            };
            ((1..16384).contains(&a) && (1..16384).contains(&b) && (0..=7).contains(&c)).then_some(CatName::Tyc(a, b, c))
        }
        _ => {
            let (z, n) = match nums.as_slice() {
                [z, n] => (num(z)?, num(n)?),
                [zn] if zn.len() == 9 => (num(&zn[..3])?, num(&zn[3..])?),
                _ => return None,
            };
            ((1..=UCAC_ZONES).contains(&z) && n > 0).then_some(CatName::Ucac4(z, n))
        }
    }
}

/// 開いた表。
pub struct LocalCatalog {
    path: PathBuf,
    file: File,
    n_bands: u32,
    n_stars: u64,
    n_cells: u32,
    hip_len: u32,
    n_tyc: u32,
    ucac_total: u32,
    n_alt: u32,
    sao_len: u32,
    xz_len: u32,
    zc_len: u32,
    /// 位置の元期(J2017.5)
    pub epoch: f64,
    /// Gaia の星はこの等級(G)まで全部入っている(それより暗い星は星表番号から指される星だけ)
    pub gmax: f32,
    notice_len: u32,
    offs: [u64; N_SECTIONS],
    /// 作った日など
    pub build: String,
}

impl std::fmt::Debug for LocalCatalog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LocalCatalog").field("path", &self.path).field("n_stars", &self.n_stars).field("build", &self.build).finish()
    }
}

fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(b[i..i + 4].try_into().expect("4 バイト"))
}
fn u64_at(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(b[i..i + 8].try_into().expect("8 バイト"))
}

impl LocalCatalog {
    /// インデックスファイルの置き場所にある表のパス。
    pub fn path_in(index_dir: &Path) -> PathBuf {
        index_dir.join(FILE_NAME)
    }

    /// 表を開いてヘッダーを確かめる。各セクションがファイルに収まるかまで見る。
    pub fn open(path: &Path) -> Result<Self, String> {
        let mut file = File::open(path).map_err(|e| trf!("{} を開けません: {e}", "Cannot open {}: {e}", path.display()))?;
        let len = file.metadata().map_err(|e| e.to_string())?.len();
        let mut h = vec![0u8; HEADER];
        file.read_exact(&mut h).map_err(|_| trf!("{} はクロスマッチ表ではありません(短すぎます)", "{} is not a crossmatch table (too short)", path.display()))?;
        if &h[..8] != MAGIC {
            return Err(trf!("{} はクロスマッチ表ではありません", "{} is not a crossmatch table", path.display()));
        }
        let version = u32_at(&h, 8);
        if version != VERSION {
            return Err(trf!(
                "クロスマッチ表の形式のバージョン {version} は読めません(この zahyou が読めるのは {VERSION})。zahyou を更新してください",
                "Crossmatch table format version {version} is not supported (this zahyou reads version {VERSION}). Please update zahyou"
            ));
        }
        let mut offs = [0u64; N_SECTIONS];
        for (k, o) in offs.iter_mut().enumerate() {
            *o = u64_at(&h, 72 + 8 * k);
        }
        let build = String::from_utf8_lossy(&h[216..280]).trim_end_matches('\0').to_string();
        let c = LocalCatalog {
            path: path.to_path_buf(),
            file,
            n_bands: u32_at(&h, 12),
            n_stars: u64_at(&h, 16),
            n_cells: u32_at(&h, 24),
            hip_len: u32_at(&h, 28),
            n_tyc: u32_at(&h, 32),
            ucac_total: u32_at(&h, 36),
            epoch: f64::from_le_bytes(h[40..48].try_into().expect("8 バイト")),
            gmax: f32::from_le_bytes(h[48..52].try_into().expect("4 バイト")),
            notice_len: u32_at(&h, 52),
            n_alt: u32_at(&h, 56),
            sao_len: u32_at(&h, 60),
            xz_len: u32_at(&h, 64),
            zc_len: u32_at(&h, 68),
            offs,
            build,
        };
        // 各セクションの大きさとファイルの長さが合うか(途中までしか無いファイルを早めに見つける)
        let n = c.n_stars;
        let sizes: [u64; N_SECTIONS] = [
            4 * (u64::from(c.n_bands) + 1),
            4 * (u64::from(c.n_cells) + 1),
            4 * n,
            4 * n,
            2 * n,
            2 * n,
            2 * n,
            4 * u64::from(c.n_alt),
            u64::from(c.n_alt),
            4 * u64::from(c.hip_len),
            4 * u64::from(c.n_tyc),
            4 * u64::from(c.n_tyc),
            4 * (u64::from(UCAC_ZONES) + 1),
            4 * u64::from(c.ucac_total),
            4 * u64::from(c.sao_len),
            4 * u64::from(c.xz_len),
            4 * u64::from(c.zc_len),
            u64::from(c.notice_len),
        ];
        for (k, (o, s)) in c.offs.iter().zip(sizes).enumerate() {
            if *o < HEADER as u64 || o.checked_add(s).is_none_or(|e| e > len) {
                return Err(trf!(
                    "{} が壊れているか、途中までしかありません(セクション {k})",
                    "{} is corrupted or incomplete (section {k})",
                    path.display()
                ));
            }
        }
        if c.n_bands == 0 || c.n_cells == 0 || u64::from(u32::MAX) <= n {
            return Err(trf!("{} の中身が正しくありません", "The contents of {} are invalid", path.display()));
        }
        Ok(c)
    }

    /// 星の数。
    pub fn len(&self) -> u64 {
        self.n_stars
    }

    /// 星が 1 つも無いか。
    pub fn is_empty(&self) -> bool {
        self.n_stars == 0
    }

    /// 出典とライセンスの文。
    pub fn notice(&mut self) -> Result<String, String> {
        let b = self.read_bytes(Sec::Notice, 0, self.notice_len as usize)?;
        Ok(String::from_utf8_lossy(&b).into_owned())
    }

    fn read_bytes(&mut self, sec: Sec, byte_off: u64, len: usize) -> Result<Vec<u8>, String> {
        // 長さは表の中の値から決まるので、壊れた表で落ちないように、失敗を受けられる形で確保する
        let mut b = Vec::new();
        b.try_reserve_exact(len).map_err(|_| self.corrupt())?;
        b.resize(len, 0u8);
        self.file
            .seek(SeekFrom::Start(self.offs[sec as usize] + byte_off))
            .and_then(|_| self.file.read_exact(&mut b))
            .map_err(|e| trf!("{} を読めません: {e}", "Cannot read {}: {e}", self.path.display()))?;
        Ok(b)
    }

    /// 中の値が食い違っているときの文(ヘッダーと大きさは合っているが、中身が壊れている)
    fn corrupt(&self) -> String {
        trf!(
            "{} が壊れています。ダウンロードし直してください",
            "{} is corrupted. Please download it again",
            self.path.display()
        )
    }

    fn u32s(&mut self, sec: Sec, i: u64, n: usize) -> Result<Vec<u32>, String> {
        let b = self.read_bytes(sec, 4 * i, 4 * n)?;
        Ok(b.as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect())
    }

    fn i32s(&mut self, sec: Sec, i: u64, n: usize) -> Result<Vec<i32>, String> {
        let b = self.read_bytes(sec, 4 * i, 4 * n)?;
        Ok(b.as_chunks::<4>().0.iter().map(|c| i32::from_le_bytes(*c)).collect())
    }

    fn u32_one(&mut self, sec: Sec, i: u64) -> Result<u32, String> {
        Ok(self.u32s(sec, i, 1)?[0])
    }

    /// 番号 `i` の星。
    pub fn star(&mut self, i: u32) -> Result<LocalStar, String> {
        if u64::from(i) >= self.n_stars {
            return Err(trf!("星の番号 {i} が表の外です", "Star number {i} is outside the table"));
        }
        let k = u64::from(i);
        let ra = self.i32s(Sec::Ra, k, 1)?[0];
        let dec = self.i32s(Sec::Dec, k, 1)?[0];
        let two = |b: Vec<u8>| [b[0], b[1]];
        let pmra = i16::from_le_bytes(two(self.read_bytes(Sec::Pmra, 2 * k, 2)?));
        let pmdec = i16::from_le_bytes(two(self.read_bytes(Sec::Pmdec, 2 * k, 2)?));
        let g = u16::from_le_bytes(two(self.read_bytes(Sec::Gmag, 2 * k, 2)?));
        let source = self.source_of(i, g)?;
        Ok(LocalStar {
            ra: f64::from(ra) / 3.6e6,
            dec: f64::from(dec) / 3.6e6,
            pm: (pmra != PM_NONE && pmdec != PM_NONE).then(|| (f64::from(pmra), f64::from(pmdec))),
            mag: (g & G_NONE != G_NONE).then(|| f64::from(g & G_NONE) / 1000.0 - MAG_OFFSET),
            source,
            index: i,
        })
    }

    /// 番号 `i`(gmag が `g`)の星の位置の出典。DR4 でない星は alt_idx(昇順)を二分探索して alt_src を読む。
    fn source_of(&mut self, i: u32, g: u16) -> Result<PosSource, String> {
        if g & NOT_DR4 == 0 {
            return Ok(PosSource::GaiaDr4);
        }
        let (mut lo, mut hi) = (0u64, u64::from(self.n_alt));
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.u32_one(Sec::AltIdx, mid)? < i {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        if lo >= u64::from(self.n_alt) || self.u32_one(Sec::AltIdx, lo)? != i {
            return Err(trf!(
                "{} が壊れています(星 {i} の位置の出典が無い)",
                "{} is corrupted (no position source for star {i})",
                self.path.display()
            ));
        }
        let c = self.read_bytes(Sec::AltSrc, lo, 1)?[0];
        PosSource::from_code(c).ok_or_else(|| {
            trf!("{} が壊れています(位置の出典 {c})", "{} is corrupted (position source {c})", self.path.display())
        })
    }

    /// 星表番号で検索する。表に無ければ Ok(None)。番号はあるが位置のデータが無い番号(削除・空のレコードなど)も Ok(None)
    /// で、どちらかは [`Self::no_position`] で分かる。
    pub fn lookup(&mut self, name: CatName) -> Result<Option<LocalStar>, String> {
        match self.index_of(name)? {
            Some(i) if i != NONE && i != EMPTY => self.star(i).map(Some),
            _ => Ok(None),
        }
    }

    /// 星表に番号はあるが、位置のデータがどこにも無い番号か(XZ・ZC の空のレコードなど)。
    pub fn no_position(&mut self, name: CatName) -> Result<bool, String> {
        Ok(self.index_of(name)? == Some(EMPTY))
    }

    /// 星表番号 → 表のインデックスの値(星の番号・NONE・EMPTY)。インデックスの範囲の外なら None。
    fn index_of(&mut self, name: CatName) -> Result<Option<u32>, String> {
        let idx = match name {
            CatName::Hip(n) => {
                if n >= self.hip_len {
                    return Ok(None);
                }
                self.u32_one(Sec::HipIdx, u64::from(n))?
            }
            CatName::Tyc(a, b, c) => {
                let key = (a << 17) | (b << 3) | c;
                // 昇順のキーを二分探索
                let (mut lo, mut hi) = (0u64, u64::from(self.n_tyc));
                while lo < hi {
                    let mid = (lo + hi) / 2;
                    if self.u32_one(Sec::TycKey, mid)? < key {
                        lo = mid + 1;
                    } else {
                        hi = mid;
                    }
                }
                if lo >= u64::from(self.n_tyc) || self.u32_one(Sec::TycKey, lo)? != key {
                    return Ok(Some(NONE));
                }
                self.u32_one(Sec::TycIdx, lo)?
            }
            CatName::Ucac4(z, n) => {
                let se = self.u32s(Sec::UcacZoneStart, u64::from(z - 1), 2)?;
                let (s, e) = (u64::from(se[0]), u64::from(se[1]));
                if e > u64::from(self.ucac_total) || s > e || u64::from(n) > e - s {
                    return Ok(Some(NONE));
                }
                self.u32_one(Sec::UcacIdx, s + u64::from(n) - 1)?
            }
            CatName::Sao(n) | CatName::Xz(n) | CatName::Zc(n) => {
                let (sec, len) = match name {
                    CatName::Sao(_) => (Sec::SaoIdx, self.sao_len),
                    CatName::Xz(_) => (Sec::XzIdx, self.xz_len),
                    _ => (Sec::ZcIdx, self.zc_len),
                };
                if n >= len {
                    return Ok(None);
                }
                self.u32_one(sec, u64::from(n))?
            }
        };
        if idx == EMPTY && !matches!(name, CatName::Sao(_) | CatName::Xz(_) | CatName::Zc(_)) {
            return Err(trf!(
                "{} が壊れています({name} のインデックスの値)",
                "{} is corrupted (index value for {name})",
                self.path.display()
            ));
        }
        Ok(Some(idx))
    }

    /// (ra, dec) から `radius_arcsec` 以内でいちばん近い G ≤ [`Self::gmax`] の Gaia の星と、その範囲にある
    /// そういう星の数。無ければ Ok(None)。
    ///
    /// 表には暗い星や Gaia でない星も入っているが、全部そろっているのは G ≤ gmax の Gaia の星だけなので、それだけから選ぶ
    /// (一部しか無い暗い星から選ぶと、VizieR で選ぶ星と食い違いやすい)。位置は表の元期(J2017.5)のものと比べる。
    pub fn nearest(&mut self, ra: f64, dec: f64, radius_arcsec: f64) -> Result<Option<(LocalStar, usize)>, String> {
        let r = radius_arcsec / 3600.0;
        let nb = self.n_bands;
        let band = |d: f64| (((d + 90.0) / BAND_DEG).floor().max(0.0) as u32).min(nb - 1);
        let (b0, b1) = (band(dec - r), band(dec + r));
        let firsts = self.u32s(Sec::BandFirstCell, u64::from(b0), (b1 - b0 + 2) as usize)?;
        let ra = ra.rem_euclid(360.0);
        let mut best: Option<(u32, f64)> = None;
        let mut count = 0usize;
        for b in b0..=b1 {
            let (f0, f1) = (firsts[(b - b0) as usize], firsts[(b - b0 + 1) as usize]);
            if f0 > f1 || f1 > self.n_cells {
                return Err(self.corrupt());
            }
            let nc = f1 - f0;
            if nc == 0 {
                continue;
            }
            // 赤緯帯の中でいちばん極に近い赤緯で、赤経の幅を出す
            let lo = -90.0 + BAND_DEG * f64::from(b);
            let edge = (lo.abs()).max((lo + BAND_DEG).abs()).min(90.0);
            let maxd = edge.min(dec.abs() + r);
            let cosd = maxd.to_radians().cos();
            let ranges: Vec<(u32, u32)> = if cosd < 1e-6 || r / cosd >= 180.0 || nc == 1 {
                vec![(0, nc - 1)]
            } else {
                let w = r / cosd;
                let cell = |a: f64| ((a / 360.0 * f64::from(nc)).floor() as i64).rem_euclid(i64::from(nc)) as u32;
                let (c0, c1) = (cell(ra - w), cell(ra + w));
                if c0 <= c1 { vec![(c0, c1)] } else { vec![(c0, nc - 1), (0, c1)] }
            };
            for (c0, c1) in ranges {
                let se = self.u32s(Sec::CellStart, u64::from(f0 + c0), (c1 - c0 + 2) as usize)?;
                let (Some(&s), Some(&e)) = (se.first(), se.last()) else { continue };
                if s > e || u64::from(e) > self.n_stars || !se.is_sorted() {
                    return Err(self.corrupt());
                }
                if e == s {
                    continue;
                }
                let n = (e - s) as usize;
                let ras = self.i32s(Sec::Ra, u64::from(s), n)?;
                let decs = self.i32s(Sec::Dec, u64::from(s), n)?;
                let gs = self.read_bytes(Sec::Gmag, 2 * u64::from(s), 2 * n)?;
                for (j, (a, d)) in ras.iter().zip(&decs).enumerate() {
                    let sep = crate::target::separation_deg(ra, dec, f64::from(*a) / 3.6e6, f64::from(*d) / 3.6e6);
                    if sep > r {
                        continue;
                    }
                    let g = u16::from_le_bytes([gs[2 * j], gs[2 * j + 1]]);
                    let gmax_ok = g & G_NONE != G_NONE && f64::from(g & G_NONE) / 1000.0 - MAG_OFFSET <= f64::from(self.gmax);
                    if !gmax_ok || !self.source_of(s + j as u32, g)?.is_gaia() {
                        continue;
                    }
                    count += 1;
                    if best.is_none_or(|(_, bs)| sep < bs) {
                        best = Some((s + j as u32, sep));
                    }
                }
            }
        }
        match best {
            Some((i, _)) => Ok(Some((self.star(i)?, count))),
            None => Ok(None),
        }
    }
}

/// 配っている表(このバージョンの zahyou が読む表)。URL・大きさ・SHA256。
#[derive(Clone, Debug)]
pub struct TableSource {
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

/// 配っている表の URL(GitHub の Release「v12」のアセット。表を使い始めた版の Release に置いた)。
/// 表を作り直したら新しい版の Release に置いて、ここと大きさ・SHA256 を書き換える。前の版の exe は前の URL を使い続けるので、
/// 表を置いた Release は消さない。
pub const TABLE_URL: &str = "https://github.com/Akashi3060/zahyou/releases/download/v12/gaia-dr4-g16.zgaia";
/// 配っている表の大きさ [バイト](表を作り直したら書き換える)
pub const TABLE_SIZE: u64 = 2_137_636_640;
/// 配っている表の SHA256
pub const TABLE_SHA256: &str = "1e22341cc7bcbf255374a781bac59d79625b2aa9bd93c446113a62db49a42abb";

/// 配っている表。
pub fn table_source() -> TableSource {
    TableSource { url: TABLE_URL.into(), size: TABLE_SIZE, sha256: TABLE_SHA256.into() }
}

/// 置き場所にある表の状態(画面に出す 1 行)。Ok(Some(星の数)) = 使える、Ok(None) = 無い、Err = 壊れている。
pub fn table_state(index_dir: &Path) -> Result<Option<u64>, String> {
    let p = LocalCatalog::path_in(index_dir);
    if !p.is_file() {
        return Ok(None);
    }
    LocalCatalog::open(&p).map(|c| Some(c.len()))
}

/// 表をダウンロードして `index_dir` に置く。途中で止めても次は続きから(`.part` を残す)。
///
/// 大きさと SHA256 が合い、開けることを確かめてから名前を変える。すでに同じ中身の表があれば何もしない。
pub fn fetch_table(
    src: &TableSource,
    index_dir: &Path,
    progress: &dyn Fn(u64, u64),
    stop: &dyn Fn() -> bool,
    log: &dyn Fn(&str),
) -> Result<PathBuf, crate::NetError> {
    use crate::NetError;
    let fail = |m: String| {
        log(&m);
        NetError::Failed(m)
    };
    if src.size == 0 || src.sha256.len() != 64 {
        return Err(fail(
            tr(
                "このバージョンの zahyou には、ダウンロードするクロスマッチ表がまだ決まっていません。",
                "This version of zahyou has no crossmatch table to download yet.",
            )
            .into(),
        ));
    }
    std::fs::create_dir_all(index_dir)
        .map_err(|e| fail(trf!("{} を作れません ({e})", "Cannot create {} ({e})", index_dir.display())))?;
    let dest = LocalCatalog::path_in(index_dir);
    if dest.is_file() && std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0) == src.size {
        log(tr("同じ大きさの表がすでにあります。中身を確かめています...", "A table of the same size already exists. Verifying its contents..."));
        match crate::update::sha256_file(&dest, stop) {
            Ok(Some(h)) if h == src.sha256 => {
                log(tr("クロスマッチ表はもう入っています。", "The crossmatch table is already installed."));
                return Ok(dest);
            }
            Ok(None) => return Err(NetError::Cancelled),
            _ => log(tr("中身が違うので、ダウンロードし直します。", "The contents differ, so it will be downloaded again.")),
        }
    }
    let part = index_dir.join(format!("{FILE_NAME}.part"));
    let have = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if let Ok(free) = fs4::available_space(index_dir)
        && free < src.size.saturating_sub(have) + (256 << 20)
    {
        return Err(fail(trf!(
            "{} の空きが足りません (要るのは約 {:.1} GB、空きは {:.1} GB)",
            "Not enough free space on {} (need about {:.1} GB, {:.1} GB free)",
            index_dir.display(),
            (src.size - have) as f64 / 1e9,
            free as f64 / 1e9
        )));
    }
    if have > 0 {
        log(&trf!(
            "前回の続きからダウンロードします ({:.1} / {:.1} GB)",
            "Resuming the download ({:.1} / {:.1} GB)",
            have as f64 / 1e9,
            src.size as f64 / 1e9
        ));
    } else {
        log(&trf!(
            "クロスマッチ表をダウンロードしています ({:.1} GB)...",
            "Downloading the crossmatch table ({:.1} GB)...",
            src.size as f64 / 1e9
        ));
    }
    let done = std::cell::Cell::new(have as i64);
    let mut account = |n: i64| {
        done.set((done.get() + n).max(0));
        progress(done.get() as u64, src.size);
    };
    progress(have, src.size);
    let opts = crate::http::ResumeOpts { segment: 32 << 20, ..Default::default() };
    crate::http::resume_download(&src.url, &part, Some(src.size), &opts, &mut account, stop, log, FILE_NAME)?;
    log(tr("中身を確かめています (SHA256)...", "Verifying the contents (SHA256)..."));
    let h = match crate::update::sha256_file(&part, stop).map_err(fail)? {
        Some(h) => h,
        None => return Err(NetError::Cancelled),
    };
    if h != src.sha256 {
        let _ = std::fs::remove_file(&part);
        return Err(fail(trf!(
            "中身が合いません (SHA256 {h})。捨てました。もう一度ダウンロードしてください。",
            "The contents do not match (SHA256 {h}). The file was discarded. Please download it again."
        )));
    }
    LocalCatalog::open(&part).map_err(fail)?;
    std::fs::rename(&part, &dest).map_err(|e| fail(trf!("{} に置けません ({e})", "Cannot place the file at {} ({e})", dest.display())))?;
    log(&trf!("クロスマッチ表を {} に置きました。", "The crossmatch table was placed at {}.", dest.display()));
    Ok(dest)
}

/// 位置を固有運動で `dt_yr` 年後の位置に換算する(ベクトルで計算するので極の近くでも壊れない。視差と視線速度は無視)。
pub fn propagate(ra: f64, dec: f64, pm: (f64, f64), dt_yr: f64) -> (f64, f64) {
    let mas = std::f64::consts::PI / 180.0 / 3.6e6;
    let (sa, ca) = ra.to_radians().sin_cos();
    let (sd, cd) = dec.to_radians().sin_cos();
    let p = [cd * ca, cd * sa, sd];
    let era = [-sa, ca, 0.0];
    let ede = [-sd * ca, -sd * sa, cd];
    let (ka, kd) = (pm.0 * mas * dt_yr, pm.1 * mas * dt_yr);
    let q: Vec<f64> = (0..3).map(|i| p[i] + ka * era[i] + kd * ede[i]).collect();
    let norm = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt();
    let ra2 = q[1].atan2(q[0]).to_degrees().rem_euclid(360.0);
    let dec2 = (q[2] / norm).clamp(-1.0, 1.0).asin().to_degrees();
    (ra2, dec2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(parse_cat_name("HIP 12345"), Some(CatName::Hip(12345)));
        assert_eq!(parse_cat_name("hip12345"), Some(CatName::Hip(12345)));
        assert_eq!(parse_cat_name(" HIP-7 "), Some(CatName::Hip(7)));
        assert_eq!(parse_cat_name("TYC 1234-567-1"), Some(CatName::Tyc(1234, 567, 1)));
        assert_eq!(parse_cat_name("tyc1234-00567-2"), Some(CatName::Tyc(1234, 567, 2)));
        assert_eq!(parse_cat_name("TYC 1234-567"), Some(CatName::Tyc(1234, 567, 1)));
        assert_eq!(parse_cat_name("TYC 1234 567 3"), Some(CatName::Tyc(1234, 567, 3)));
        assert_eq!(parse_cat_name("UCAC4 660-021020"), Some(CatName::Ucac4(660, 21020)));
        assert_eq!(parse_cat_name("ucac4-660-021020"), Some(CatName::Ucac4(660, 21020)));
        assert_eq!(parse_cat_name("UCAC4  660 21020"), Some(CatName::Ucac4(660, 21020)));
        assert_eq!(parse_cat_name("UCAC4 660021020"), Some(CatName::Ucac4(660, 21020)));
        assert_eq!(parse_cat_name("UCAC4 901-000001"), None);
        assert_eq!(parse_cat_name("TYC 1234-567-8"), None);
        // SIMBAD にだけある TYC の名前(3 つ目の番号が 0・5・7)
        assert_eq!(parse_cat_name("TYC 3429-1530-0"), Some(CatName::Tyc(3429, 1530, 0)));
        assert_eq!(parse_cat_name("TYC 4030-9-7"), Some(CatName::Tyc(4030, 9, 7)));
        assert_eq!(parse_cat_name("HIP 0"), None);
        assert_eq!(parse_cat_name("HIP 12a"), None);
        assert_eq!(parse_cat_name("HD 12345"), None);
        assert_eq!(parse_cat_name("Vega"), None);
        assert_eq!(parse_cat_name("UCAC4"), None);
        assert_eq!(parse_cat_name("HIPPARCOS 1"), None);
        // SAO・XZ・ZC と、Occult の月の掩蔽の予報の形(R = ZC、S = SAO、X = XZ)
        assert_eq!(parse_cat_name("SAO 98765"), Some(CatName::Sao(98765)));
        assert_eq!(parse_cat_name("sao-1"), Some(CatName::Sao(1)));
        assert_eq!(parse_cat_name("XZ 12345"), Some(CatName::Xz(12345)));
        assert_eq!(parse_cat_name("xz12345"), Some(CatName::Xz(12345)));
        assert_eq!(parse_cat_name("ZC 1234"), Some(CatName::Zc(1234)));
        assert_eq!(parse_cat_name("R1234"), Some(CatName::Zc(1234)));
        assert_eq!(parse_cat_name("R 1234"), Some(CatName::Zc(1234)));
        assert_eq!(parse_cat_name("S98765"), Some(CatName::Sao(98765)));
        assert_eq!(parse_cat_name("X 54376"), Some(CatName::Xz(54376)));
        assert_eq!(parse_cat_name("SAO 0"), None);
        assert_eq!(parse_cat_name("SAO 12 34"), None);
        assert_eq!(parse_cat_name("R Leo"), None);
        assert_eq!(parse_cat_name("Ross 128"), None);
        assert_eq!(parse_cat_name("Sirius"), None);
        assert_eq!(parse_cat_name("XZ"), None);
        assert_eq!(parse_cat_name("ZCas"), None);
        assert_eq!(CatName::Sao(7).to_string(), "SAO 7");
        assert_eq!(CatName::Xz(54376).to_string(), "XZ 54376");
        assert_eq!(CatName::Zc(3539).to_string(), "ZC 3539");
    }

    #[test]
    fn name_display() {
        assert_eq!(CatName::Ucac4(5, 21).to_string(), "UCAC4 005-000021");
        assert_eq!(CatName::Tyc(1, 2, 1).to_string(), "TYC 1-2-1");
    }

    #[test]
    fn propagate_small() {
        // 赤緯方向に 1000 mas/年 で 10 年 → 10″
        let (ra, dec) = propagate(10.0, 20.0, (0.0, 1000.0), 10.0);
        assert!((ra - 10.0).abs() < 1e-12);
        assert!(((dec - 20.0) * 3600.0 - 10.0).abs() < 1e-6);
        // 赤経方向は cosδ で割った分だけ動く
        let (ra, _) = propagate(10.0, 60.0, (1000.0, 0.0), 10.0);
        assert!(((ra - 10.0) * 3600.0 * 60f64.to_radians().cos() - 10.0).abs() < 1e-4);
    }
}
