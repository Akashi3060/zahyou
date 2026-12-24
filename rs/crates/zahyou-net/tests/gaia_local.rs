//! ローカルのクロスマッチ表(gaia_local)を、テストの中で作った小さな表で確かめる。
//!
//! 表はファイル形式の説明(docs/gaia-dr4-local.md・tools/gaia-dr4/zgaia.py)どおりにここで書く。
//! 本物の表は使わない(数 GB あり、リポジトリに入れない)。
mod common;

use common::*;
use std::path::Path;
use zahyou_net::gaia_local::{CatName, LocalCatalog, PosSource, parse_cat_name};
use zahyou_net::target;

const NONE: u32 = u32::MAX;
/// 番号はあるが位置のデータが無い(nums の星の番号に usize::MAX を書くとこれになる)
const EMPTY: u32 = u32::MAX - 1;

struct Star {
    ra: f64,
    dec: f64,
    pm: Option<(i16, i16)>,
    g: Option<f64>,
    src: PosSource,
}

fn st(ra: f64, dec: f64, g: f64) -> Star {
    Star { ra, dec, pm: Some((10, -20)), g: Some(g), src: PosSource::GaiaDr4 }
}

/// 表を書く。赤緯帯は 900、赤緯帯ごとのセルは `cells` 個。星表番号は (HIP, 星), (TYC のキー, 星), (UCAC4 のゾーン, 番号, 星)、
/// (SAO・XZ・ZC の種類 'S'・'X'・'Z', 番号, 星)。返すのは、渡した星の順番 → 表の中の番号。
fn write_table(
    path: &Path,
    stars: &[Star],
    cells: u32,
    hip: &[(u32, usize)],
    tyc: &[((u32, u32, u32), usize)],
    ucac: &[(u32, u32, usize)],
    nums: &[(char, u32, usize)],
) -> Vec<u32> {
    let n_bands = 900u32;
    let band = |d: f64| (((d + 90.0) / 0.2).floor().max(0.0) as u32).min(n_bands - 1);
    let cell_of = |ra: f64, dec: f64| {
        let b = band(dec);
        let c = ((ra.rem_euclid(360.0) / 360.0 * f64::from(cells)).floor() as u32).min(cells - 1);
        b * cells + c
    };
    let mut order: Vec<usize> = (0..stars.len()).collect();
    order.sort_by(|&a, &b| {
        (cell_of(stars[a].ra, stars[a].dec), stars[a].ra).partial_cmp(&(cell_of(stars[b].ra, stars[b].dec), stars[b].ra)).unwrap()
    });
    let mut pos = vec![0u32; stars.len()];
    for (k, &i) in order.iter().enumerate() {
        pos[i] = k as u32;
    }
    let n_cells = n_bands * cells;
    let band_first: Vec<u32> = (0..=n_bands).map(|b| b * cells).collect();
    let mut cell_start = vec![0u32; n_cells as usize + 1];
    for &i in &order {
        cell_start[cell_of(stars[i].ra, stars[i].dec) as usize + 1] += 1;
    }
    for c in 0..n_cells as usize {
        cell_start[c + 1] += cell_start[c];
    }
    let mas = |x: f64| (x * 3.6e6).round() as i32;
    let ra: Vec<i32> = order.iter().map(|&i| mas(stars[i].ra.rem_euclid(360.0))).collect();
    let dec: Vec<i32> = order.iter().map(|&i| mas(stars[i].dec)).collect();
    let pmra: Vec<i16> = order.iter().map(|&i| stars[i].pm.map_or(i16::MIN, |p| p.0)).collect();
    let pmdec: Vec<i16> = order.iter().map(|&i| stars[i].pm.map_or(i16::MIN, |p| p.1)).collect();
    let gmag: Vec<u16> = order
        .iter()
        .map(|&i| {
            stars[i].g.map_or(0x7FFF, |g| ((g + 2.0) * 1000.0).round() as u16) | if stars[i].src == PosSource::GaiaDr4 { 0 } else { 0x8000 }
        })
        .collect();
    // 位置が Gaia DR4 でない星の番号(昇順)と、その出典の番号
    let code = |s: PosSource| match s {
        PosSource::GaiaDr4 => 0u8,
        PosSource::GaiaDr3 => 1,
        PosSource::Hipparcos2007 => 2,
        PosSource::Hipparcos1997 => 3,
        PosSource::Tycho2 => 4,
        PosSource::Tycho1 => 5,
        PosSource::Ucac4 => 6,
        PosSource::Xz80q => 7,
        PosSource::Sao => 8,
        PosSource::Simbad => 9,
        PosSource::Xz80n => 10,
        PosSource::Xz80p => 11,
        PosSource::Zc => 12,
    };
    let mut alt: Vec<(u32, u8)> =
        (0..stars.len()).filter(|&i| stars[i].src != PosSource::GaiaDr4).map(|i| (pos[i], code(stars[i].src))).collect();
    alt.sort();
    let hip_len = hip.iter().map(|h| h.0).max().unwrap_or(0) + 1;
    let mut hip_idx = vec![NONE; hip_len as usize];
    for &(h, s) in hip {
        hip_idx[h as usize] = pos[s];
    }
    let mut tk: Vec<(u32, u32)> = tyc.iter().map(|&((a, b, c), s)| ((a << 17) | (b << 3) | c, pos[s])).collect();
    tk.sort();
    // UCAC4: ゾーンごとの星の数は 3(テスト用)。ゾーン z の番号 1〜3
    let per_zone = 3u32;
    let zone_start: Vec<u32> = (0..=900).map(|z| z * per_zone).collect();
    let mut ucac_idx = vec![NONE; (900 * per_zone) as usize];
    for &(z, n, s) in ucac {
        ucac_idx[((z - 1) * per_zone + n - 1) as usize] = pos[s];
    }
    let numbered = |k: char| {
        let len = nums.iter().filter(|x| x.0 == k).map(|x| x.1).max().unwrap_or(0) + 1;
        let mut v = vec![NONE; len as usize];
        for &(_, n, s) in nums.iter().filter(|x| x.0 == k) {
            v[n as usize] = if s == usize::MAX { EMPTY } else { pos[s] };
        }
        v
    };
    let (sao_idx, xz_idx, zc_idx) = (numbered('S'), numbered('X'), numbered('Z'));
    let notice = "テストの表".as_bytes().to_vec();

    fn le<T: Copy>(v: &[T], f: impl Fn(T) -> Vec<u8>) -> Vec<u8> {
        v.iter().flat_map(|&x| f(x)).collect()
    }
    let parts: Vec<Vec<u8>> = vec![
        le(&band_first, |x| x.to_le_bytes().to_vec()),
        le(&cell_start, |x| x.to_le_bytes().to_vec()),
        le(&ra, |x| x.to_le_bytes().to_vec()),
        le(&dec, |x| x.to_le_bytes().to_vec()),
        le(&pmra, |x| x.to_le_bytes().to_vec()),
        le(&pmdec, |x| x.to_le_bytes().to_vec()),
        le(&gmag, |x| x.to_le_bytes().to_vec()),
        le(&alt.iter().map(|a| a.0).collect::<Vec<_>>(), |x| x.to_le_bytes().to_vec()),
        alt.iter().map(|a| a.1).collect(),
        le(&hip_idx, |x| x.to_le_bytes().to_vec()),
        le(&tk.iter().map(|t| t.0).collect::<Vec<_>>(), |x| x.to_le_bytes().to_vec()),
        le(&tk.iter().map(|t| t.1).collect::<Vec<_>>(), |x| x.to_le_bytes().to_vec()),
        le(&zone_start, |x| x.to_le_bytes().to_vec()),
        le(&ucac_idx, |x| x.to_le_bytes().to_vec()),
        le(&sao_idx, |x| x.to_le_bytes().to_vec()),
        le(&xz_idx, |x| x.to_le_bytes().to_vec()),
        le(&zc_idx, |x| x.to_le_bytes().to_vec()),
        notice.clone(),
    ];
    let mut offs = Vec::new();
    let mut p = 4096u64;
    for part in &parts {
        offs.push(p);
        p += part.len() as u64;
        p = p.div_ceil(8) * 8;
    }
    let mut h = Vec::new();
    h.extend_from_slice(b"ZGAIADR4");
    h.extend_from_slice(&3u32.to_le_bytes());
    h.extend_from_slice(&n_bands.to_le_bytes());
    h.extend_from_slice(&(stars.len() as u64).to_le_bytes());
    h.extend_from_slice(&n_cells.to_le_bytes());
    h.extend_from_slice(&hip_len.to_le_bytes());
    h.extend_from_slice(&(tk.len() as u32).to_le_bytes());
    h.extend_from_slice(&(900 * per_zone).to_le_bytes());
    h.extend_from_slice(&2017.5f64.to_le_bytes());
    h.extend_from_slice(&16.0f32.to_le_bytes());
    h.extend_from_slice(&(notice.len() as u32).to_le_bytes());
    h.extend_from_slice(&(alt.len() as u32).to_le_bytes());
    for v in [&sao_idx, &xz_idx, &zc_idx] {
        h.extend_from_slice(&(v.len() as u32).to_le_bytes());
    }
    for o in &offs {
        h.extend_from_slice(&o.to_le_bytes());
    }
    assert_eq!(h.len(), 216);
    let mut build = b"test build".to_vec();
    build.resize(64, 0);
    h.extend_from_slice(&build);
    h.resize(4096, 0);
    for part in &parts {
        h.extend_from_slice(part);
        h.resize(h.len().div_ceil(8) * 8, 0);
    }
    std::fs::write(path, h).unwrap();
    pos
}

fn stars() -> Vec<Star> {
    vec![
        st(61.911991, 41.986262, 11.5), // 0: UCAC4 660-021020 のつもり
        Star { src: PosSource::GaiaDr3, ..st(61.911991 + 3.0 / 3600.0 / 41.986262f64.to_radians().cos(), 41.986262, 13.0) }, // 1: 0 から 3″ 東、DR3 だけにある星
        st(359.9999, 10.0, 9.0),                                                             // 2: 赤経 0° の手前
        st(0.0002, 10.0, 9.5),                                                               // 3: 赤経 0° を越えた所
        st(123.0, 89.95, 8.0),                                                               // 4: 北極の近く
        Star { ra: 200.0, dec: -30.0, pm: None, g: Some(-1.09), src: PosSource::Tycho2 },    // 5: Gaia に無い星(0 等より明るい)
        Star { ra: 10.0, dec: -89.99, pm: Some((-5, 5)), g: None, src: PosSource::GaiaDr4 }, // 6: 南極、等級なし
        Star { src: PosSource::Ucac4, ..st(61.911991, 41.986262 - 1.0 / 3600.0, 15.2) },     // 7: 0 の 1″ 南、UCAC4 の位置
        Star { src: PosSource::Hipparcos2007, ..st(50.0, 20.0, 3.1) },                       // 8: Hipparcos の位置
        st(61.911991, 41.986262 + 2.0 / 3600.0, 16.5),                                       // 9: 0 の 2″ 北、G 16 等より暗い DR4
        Star { src: PosSource::Xz80q, ..st(120.0, 20.0, 11.8) },                             // 10: XZ80Q の位置
        Star { src: PosSource::Sao, pm: None, ..st(150.0, -20.0, 9.4) },                     // 11: SAO の位置
        Star { ra: 300.0, dec: 10.0, pm: None, g: None, src: PosSource::Simbad },            // 12: SIMBAD の位置(等級なし)
        Star { src: PosSource::Xz80n, ..st(250.0, 5.0, 7.7) },                               // 13: XZ80N の位置
        Star { src: PosSource::Xz80p, ..st(255.0, -15.0, 8.2) },                             // 14: XZ80P の位置
        Star { src: PosSource::Zc, pm: None, ..st(265.0, 30.0, 7.4) },                       // 15: ZC の原本の位置
    ]
}

fn table(name: &str, cells: u32) -> (TempDir, std::path::PathBuf, Vec<u32>) {
    let d = temp_dir(name);
    let p = d.join(zahyou_net::gaia_local::FILE_NAME);
    let pos = write_table(
        &p,
        &stars(),
        cells,
        &[(12345, 2), (3, 5), (5, 8)],
        &[((1234, 567, 1), 3), ((9537, 12121, 4), 4), ((1, 1, 1), 5), ((3429, 1530, 0), 12), ((4030, 9, 7), 13)],
        &[(660, 2, 0), (660, 3, 1), (1, 1, 6), (900, 3, 4), (660, 1, 7), (2, 1, 9)],
        &[
            ('S', 98765, 2),
            ('S', 7, 11),
            ('X', 12345, 3),
            ('X', 54376, 10),
            ('X', 1272, 13),
            ('X', 32226, usize::MAX),
            ('X', 32995, 14),
            ('Z', 1234, 3),
            ('Z', 3537, 10),
            ('Z', 130, 13),
            ('Z', 3335, 15),
            ('Z', 3539, usize::MAX), // 今の表の ZC に位置のデータが無い番号は無いが、形式としては入れられる
        ],
    );
    (d, p, pos)
}

#[test]
fn lookup_names() {
    for cells in [1, 4, 1800] {
        let (_d, p, pos) = table(&format!("gaia-local-names-{cells}"), cells);
        let mut c = LocalCatalog::open(&p).unwrap();
        assert_eq!(c.len(), 16);
        assert_eq!(c.epoch, 2017.5);
        assert_eq!(c.notice().unwrap(), "テストの表");
        let s = c.lookup(CatName::Ucac4(660, 2)).unwrap().unwrap();
        assert_eq!(s.index, pos[0]);
        assert!((s.ra - 61.911991).abs() < 1e-6 && (s.dec - 41.986262).abs() < 1e-6);
        assert_eq!(s.pm, Some((10.0, -20.0)));
        assert_eq!(s.mag, Some(11.5));
        assert_eq!(s.source, PosSource::GaiaDr4);
        let s = c.lookup(CatName::Ucac4(660, 3)).unwrap().unwrap();
        assert_eq!((s.index, s.source, s.mag), (pos[1], PosSource::GaiaDr3, Some(13.0)));
        let u = c.lookup(CatName::Ucac4(660, 1)).unwrap().unwrap(); // Gaia と対応付けられなかった星
        assert_eq!((u.index, u.source, u.source.mag_label()), (pos[7], PosSource::Ucac4, "magm"));
        assert_eq!(c.lookup(CatName::Ucac4(2, 2)).unwrap(), None); // 表に無い番号
        assert_eq!(c.lookup(CatName::Ucac4(660, 4)).unwrap(), None); // ゾーンの星の数を超える
        assert_eq!(c.lookup(CatName::Ucac4(900, 3)).unwrap().unwrap().index, pos[4]);
        assert_eq!(c.lookup(CatName::Ucac4(1, 1)).unwrap().unwrap().mag, None);
        assert_eq!(c.lookup(CatName::Hip(12345)).unwrap().unwrap().index, pos[2]);
        assert_eq!(c.lookup(CatName::Hip(12346)).unwrap(), None); // 表の外
        assert_eq!(c.lookup(CatName::Hip(4)).unwrap(), None);
        let g = c.lookup(CatName::Hip(3)).unwrap().unwrap();
        assert_eq!(g.source, PosSource::Tycho2);
        assert_eq!(g.pm, None);
        assert_eq!(c.lookup(CatName::Tyc(1234, 567, 1)).unwrap().unwrap().index, pos[3]);
        assert_eq!(c.lookup(CatName::Tyc(9537, 12121, 4)).unwrap().unwrap().index, pos[4]);
        let b = c.lookup(CatName::Tyc(1, 1, 1)).unwrap().unwrap();
        assert_eq!(b.index, pos[5]);
        assert!((b.mag.unwrap() + 1.09).abs() < 1e-9 && b.source == PosSource::Tycho2, "{:?}", b.mag); // 負の等級も入る
        let h = c.lookup(CatName::Hip(5)).unwrap().unwrap();
        assert_eq!((h.index, h.source, h.source.mag_label(), h.source.is_gaia()), (pos[8], PosSource::Hipparcos2007, "Hp", false));
        for k in 0..16 {
            use PosSource::*;
            let want = [
                GaiaDr4,
                GaiaDr3,
                GaiaDr4,
                GaiaDr4,
                GaiaDr4,
                Tycho2,
                GaiaDr4,
                Ucac4,
                Hipparcos2007,
                GaiaDr4,
                Xz80q,
                Sao,
                Simbad,
                Xz80n,
                Xz80p,
                Zc,
            ][k];
            assert_eq!(c.star(pos[k]).unwrap().source, want, "星 {k}");
        }
        // SAO・XZ・ZC
        assert_eq!(c.lookup(CatName::Sao(98765)).unwrap().unwrap().index, pos[2]);
        let s = c.lookup(CatName::Sao(7)).unwrap().unwrap();
        assert_eq!((s.index, s.source, s.source.label(), s.source.mag_label(), s.pm), (pos[11], PosSource::Sao, "SAO", "V", None));
        assert_eq!(c.lookup(CatName::Sao(8)).unwrap(), None); // 表に無い番号
        assert_eq!(c.lookup(CatName::Sao(98766)).unwrap(), None); // 表の外
        assert_eq!(c.lookup(CatName::Xz(12345)).unwrap().unwrap().index, pos[3]);
        let x = c.lookup(CatName::Xz(54376)).unwrap().unwrap();
        assert_eq!((x.index, x.source, x.source.label(), x.mag), (pos[10], PosSource::Xz80q, "XZ80Q", Some(11.8)));
        assert_eq!(c.lookup(CatName::Xz(54377)).unwrap(), None);
        assert_eq!(c.lookup(CatName::Zc(1234)).unwrap().unwrap().index, pos[3]);
        assert_eq!(c.lookup(CatName::Zc(3537)).unwrap().unwrap().index, pos[10]);
        assert_eq!(c.lookup(CatName::Zc(1)).unwrap(), None);
        assert_eq!(c.lookup(CatName::Zc(3540)).unwrap(), None);
        assert_eq!(c.lookup(CatName::Tyc(1234, 567, 2)).unwrap(), None);
        assert_eq!(c.lookup(CatName::Tyc(1, 1, 2)).unwrap(), None);
        assert_eq!(c.lookup(CatName::Tyc(9999, 1, 1)).unwrap(), None);
        // SIMBAD にだけある TYC の名前(3 つ目が 0・7)、XZ80N の星
        let t = c.lookup(CatName::Tyc(3429, 1530, 0)).unwrap().unwrap();
        assert_eq!((t.index, t.source, t.source.label(), t.mag, t.pm), (pos[12], PosSource::Simbad, "SIMBAD", None, None));
        let t = c.lookup(CatName::Tyc(4030, 9, 7)).unwrap().unwrap();
        assert_eq!((t.index, t.source, t.source.label(), t.source.mag_label()), (pos[13], PosSource::Xz80n, "XZ80N", "V"));
        assert_eq!(c.lookup(CatName::Tyc(3429, 1530, 1)).unwrap(), None);
        assert_eq!(c.lookup(CatName::Xz(1272)).unwrap().unwrap().index, pos[13]);
        assert_eq!(c.lookup(CatName::Zc(130)).unwrap().unwrap().index, pos[13]);
        // XZ80P の位置の XZ の星、ZC の原本の位置の ZC の星
        let x = c.lookup(CatName::Xz(32995)).unwrap().unwrap();
        assert_eq!((x.index, x.source, x.source.label(), x.source.mag_label()), (pos[14], PosSource::Xz80p, "XZ80P", "V"));
        let z = c.lookup(CatName::Zc(3335)).unwrap().unwrap();
        assert_eq!((z.index, z.source, z.source.label(), z.source.mag_label(), z.pm), (pos[15], PosSource::Zc, "ZC", "mag", None));
        // 番号はあるが位置のデータが無い番号と、表に無い番号の区別
        assert_eq!(c.lookup(CatName::Xz(32226)).unwrap(), None);
        assert!(c.no_position(CatName::Xz(32226)).unwrap());
        assert_eq!(c.lookup(CatName::Zc(3539)).unwrap(), None);
        assert!(c.no_position(CatName::Zc(3539)).unwrap());
        for n in [
            CatName::Zc(1),
            CatName::Zc(3540),
            CatName::Xz(54377),
            CatName::Sao(8),
            CatName::Xz(1272),
            CatName::Hip(4),
            CatName::Tyc(1, 1, 2),
        ] {
            assert!(!c.no_position(n).unwrap(), "{n}");
        }
    }
}

#[test]
fn nearest_star() {
    for cells in [1, 4, 1800] {
        let (_d, p, pos) = table(&format!("gaia-local-near-{cells}"), cells);
        let mut c = LocalCatalog::open(&p).unwrap();
        // G 16 等までの Gaia の星が 2 つ 5″ 以内(UCAC4 の位置の星 7 と G 16.5 の星 9 は数えない)。近い方を取る
        let (s, n) = c.nearest(61.911991 + 1.0 / 3600.0, 41.986262, 5.0).unwrap().unwrap();
        assert_eq!((s.index, n), (pos[0], 2), "cells={cells}");
        // 星 7(UCAC4)・星 9(G 16.5)のすぐそばでも、選ぶのは G 16 等までの Gaia の星
        let (s, _) = c.nearest(61.911991, 41.986262 - 1.0 / 3600.0, 5.0).unwrap().unwrap();
        assert_eq!(s.index, pos[0]);
        let (s, _) = c.nearest(61.911991, 41.986262 + 2.0 / 3600.0, 5.0).unwrap().unwrap();
        assert_eq!(s.index, pos[0]);
        assert_eq!(c.nearest(50.0, 20.0, 5.0).unwrap(), None); // Hipparcos の位置の星だけ
        let (s, n) = c.nearest(61.911991 + 2.6 / 3600.0 / 41.986262f64.to_radians().cos(), 41.986262, 5.0).unwrap().unwrap();
        assert_eq!((s.index, n), (pos[1], 2));
        // 赤経 0° をまたぐ: 359.9999 と 0.0002 は 1.06″ 離れている
        let (s, n) = c.nearest(0.0, 10.0, 5.0).unwrap().unwrap();
        assert_eq!(n, 2);
        assert_eq!(s.index, pos[2]); // 0.0001° 対 0.0002°
        let (s, _) = c.nearest(359.99995, 10.0, 0.5).unwrap().unwrap();
        assert_eq!(s.index, pos[2]);
        // 極の近く: 赤経が大きく違っても近い
        let (s, _) = c.nearest(123.0 + 180.0, 89.9999, 200.0).unwrap().unwrap();
        assert_eq!(s.index, pos[4]);
        // 南極の星 6 は等級が無いので選ばない(G 16 等までそろっていると言えない)
        assert_eq!(c.nearest(250.0, -89.9999, 60.0).unwrap(), None);
        // 何も無い所
        assert_eq!(c.nearest(100.0, 0.0, 5.0).unwrap(), None);
        assert_eq!(c.nearest(61.911991, 41.986262 + 9.0 / 3600.0, 5.0).unwrap(), None);
    }
}

#[test]
fn broken_files() {
    let d = temp_dir("gaia-local-broken");
    let p = d.join("x.zgaia");
    std::fs::write(&p, b"ZGAIADR4").unwrap();
    assert!(LocalCatalog::open(&p).unwrap_err().contains("短すぎ"));
    let mut b = vec![0u8; 4096];
    b[..8].copy_from_slice(b"NOTMAGIC");
    std::fs::write(&p, &b).unwrap();
    assert!(LocalCatalog::open(&p).unwrap_err().contains("ではありません"));
    // 途中で切れたファイル
    let (_d2, full, _) = table("gaia-local-trunc", 4);
    let bytes = std::fs::read(&full).unwrap();
    std::fs::write(&p, &bytes[..bytes.len() - 100]).unwrap();
    assert!(LocalCatalog::open(&p).unwrap_err().contains("途中まで"));
    // 形式のバージョンが違う
    let mut v = bytes.clone();
    v[8] = 1;
    std::fs::write(&p, &v).unwrap();
    assert!(LocalCatalog::open(&p).unwrap_err().contains("バージョン 1"));
}

/// ヘッダーと大きさは正しいが、中の値が壊れている表。どこが壊れていても、落ちたり何 GB も確保したりせずに終わる。
#[test]
fn corrupted_contents_do_not_panic() {
    let (_d, full, _) = table("gaia-local-flip", 4);
    let good = std::fs::read(&full).unwrap();
    let d = temp_dir("gaia-local-flip-out");
    let p = d.join("x.zgaia");
    let try_all = |bytes: &[u8], what: &str| {
        std::fs::write(&p, bytes).unwrap();
        let r = std::panic::catch_unwind(|| {
            let Ok(mut c) = LocalCatalog::open(&p) else { return };
            for (ra, dec) in [(61.911991, 41.0), (0.0, 0.0), (359.9999, -89.9999), (12.0, 89.9999), (180.0, -45.0)] {
                let _ = c.nearest(ra, dec, 5.0);
            }
            for n in ["HIP 1", "TYC 1-1-1", "UCAC4 660-000002", "SAO 1", "X1", "R1"] {
                if let Some(cn) = zahyou_net::gaia_local::parse_cat_name(n) {
                    let _ = c.lookup(cn);
                }
            }
        });
        assert!(r.is_ok(), "{what} で panic");
    };
    // 4 バイトずつ、大きな値・0 に置き換える(先頭のヘッダーも、中の表も)
    let step = (good.len() / 600).max(1) * 4;
    for at in (0..good.len().saturating_sub(4)).step_by(step.max(4)) {
        for v in [[0xffu8; 4], [0u8; 4], [0xff, 0xff, 0xff, 0x7f]] {
            let mut b = good.clone();
            b[at..at + 4].copy_from_slice(&v);
            try_all(&b, &format!("{at} バイト目"));
        }
    }
    // ヘッダーの後ろを全部同じ値に
    for v in [0xffu8, 0x7f, 0x01] {
        let mut b = good.clone();
        let n = b.len();
        b[4096.min(n)..].fill(v);
        try_all(&b, &format!("後ろを全部 {v:#x}"));
    }
}

/// 名前を検索する流れ: 表にある星表番号はネットを使わずに返す(オフラインでも)。表に無い名前はキャッシュへ。
#[test]
fn resolve_with_local_table() {
    let (_d0, p, _) = table("gaia-local-resolve", 4);
    let d = temp_dir("gaia-local-resolve-cache");
    let cache = d.join("cache.json");
    let log = std::sync::Mutex::new(Vec::<String>::new());
    let lg = |m: &str| log.lock().unwrap().push(m.to_string());
    // オフライン + 表にある名前
    let r = target::resolve_target_with("ucac4 660-000002", false, &cache, Some(&p), &[], &["http://127.0.0.1:9/"], &lg).unwrap();
    assert!((r.ra - 61.911991).abs() < 1e-6);
    assert!(!r.from_cache);
    assert_eq!(r.gaia, Some((Some(11.5), 1)));
    assert!(r.local.is_some());
    assert!(r.note.contains("ローカルのクロスマッチ表 (Gaia DR4"), "{}", r.note);
    // DR4 に無く DR3 にある星は、DR3 の位置で Gaia として返す
    let r = target::resolve_target_with("UCAC4 660-000003", false, &cache, Some(&p), &[], &["http://127.0.0.1:9/"], &lg).unwrap();
    assert_eq!(r.gaia, Some((Some(13.0), 1)));
    assert!(r.note.contains("Gaia DR3 の位置"), "{}", r.note);
    // 表に無い HIP 番号 → オフラインなのでキャッシュを見て、無いので失敗
    let e = target::resolve_target_with("HIP 4", false, &cache, Some(&p), &[], &["http://127.0.0.1:9/"], &lg).unwrap_err();
    assert!(e.contains("オフライン"));
    assert!(log.lock().unwrap().iter().any(|l| l.contains("HIP 4 はローカルのクロスマッチ表にありません")));
    // 番号はあるが位置のデータが無い XZ(Occult の予報の形 X32226)。オフラインなので失敗し、そう書く
    let e = target::resolve_target_with("X32226", false, &cache, Some(&p), &[], &["http://127.0.0.1:9/"], &lg).unwrap_err();
    assert!(e.contains("オフライン"));
    assert!(
        log.lock().unwrap().iter().any(|l| l.contains("XZ 32226 は星表に番号だけがあり、位置のデータがありません")),
        "{:?}",
        log.lock().unwrap()
    );
    // Gaia に無い星は「Gaia で精密化」扱いにしない。位置の出典と等級の種類を書く
    let r = target::resolve_target_with("HIP 3", false, &cache, Some(&p), &[], &["http://127.0.0.1:9/"], &lg).unwrap();
    assert_eq!(r.gaia, None);
    assert!(r.note.contains("Tycho-2 の位置") && r.note.contains("VT=-1.09"), "{}", r.note);
    let r = target::resolve_target_with("HIP 5", false, &cache, Some(&p), &[], &["http://127.0.0.1:9/"], &lg).unwrap();
    assert!(r.note.contains("Hipparcos(2007 年版) の位置") && r.note.contains("Hp=3.10"), "{}", r.note);
    let r = target::resolve_target_with("UCAC4 660-000001", false, &cache, Some(&p), &[], &["http://127.0.0.1:9/"], &lg).unwrap();
    assert!(r.note.contains("UCAC4 の位置") && r.note.contains("magm=15.20"), "{}", r.note);
    // 表のファイルが無ければ今までどおり(何もログに書かない)
    let n0 = log.lock().unwrap().len();
    let missing = d.join("none.zgaia");
    assert!(target::resolve_target_with("UCAC4 660-000002", false, &cache, Some(&missing), &[], &["http://127.0.0.1:9/"], &lg).is_err());
    assert!(!log.lock().unwrap()[n0..].iter().any(|l| l.contains("クロスマッチ表")));
    // 星表番号の読み取り
    assert_eq!(parse_cat_name("UCAC4 660-000002"), Some(CatName::Ucac4(660, 2)));
}

/// オンライン: Sesame の座標をローカルのクロスマッチ表の星で精密化し、VizieR には問い合わせない。
#[test]
fn resolve_online_refines_with_local_table() {
    let (_d, p, pos) = table("gaia-local-online", 4);
    let d = temp_dir("gaia-local-online-cache");
    let cache = d.join("cache.json");
    // Sesame の代わり: 61.9120 +41.98626 を返す。VizieR の代わりは呼ばれたら分かるようにする
    let srv = TestServer::start(|req: &Req| {
        if req.path.contains("SNV") {
            Resp::new(200, "%J 061.912000000 +41.986262000 = 04:07:38.88 +41:59:10.5\n")
        } else {
            Resp::new(500, "VizieR を呼んではいけない")
        }
    });
    let base = format!("{}/sesame/", srv.url());
    let vizier = format!("{}/vizier", srv.url());
    let log = std::sync::Mutex::new(Vec::<String>::new());
    let lg = |m: &str| log.lock().unwrap().push(m.to_string());
    let r = target::resolve_target_with("Some Star", true, &cache, Some(&p), &[base.as_str()], &[vizier.as_str()], &lg).unwrap();
    assert_eq!(r.local.as_ref().unwrap().index, pos[0]);
    assert!(r.note.contains("Gaia DR4 で精密化"), "{}", r.note);
    assert!(!srv.requests().iter().any(|q| q.path.contains("vizier")));
    // キャッシュには覚える(Sesame を使った名前なので)
    let off = target::resolve_target_with("Some Star", false, &cache, Some(&p), &[], &[vizier.as_str()], &lg).unwrap();
    assert!(off.from_cache);
}

/// 表のダウンロード: 途中で切れても続きから、SHA256 が違えば捨てる、同じ表があれば何もしない。
#[test]
fn fetch_table_resume_and_verify() {
    use sha2::{Digest, Sha256};
    let (_d0, p, _) = table("gaia-local-fetch-src", 4);
    let bytes = std::fs::read(&p).unwrap();
    let sha: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
    let body = bytes.clone();
    // 1 回目の要求は 10000 バイトで切る
    let first = std::sync::atomic::AtomicBool::new(true);
    let srv = TestServer::start(move |req: &Req| {
        let mut r = serve_bytes(req, &body, true);
        if first.swap(false, std::sync::atomic::Ordering::SeqCst) {
            r.cut_after = Some(10000);
        }
        r
    });
    let d = temp_dir("gaia-local-fetch-dst");
    let src = zahyou_net::TableSource { url: format!("{}/t.zgaia", srv.url()), size: bytes.len() as u64, sha256: sha.clone() };
    let log = std::sync::Mutex::new(Vec::<String>::new());
    let lg = |m: &str| log.lock().unwrap().push(m.to_string());
    let got = zahyou_net::fetch_table(&src, &d, &|_, _| {}, &|| false, &lg).unwrap();
    assert_eq!(std::fs::read(&got).unwrap(), bytes);
    assert!(!d.join(format!("{}.part", zahyou_net::gaia_local::FILE_NAME)).exists());
    assert_eq!(zahyou_net::table_state(&d).unwrap(), Some(16));
    // もう一度: 同じ表があるので何もしない
    let n = srv.requests().len();
    zahyou_net::fetch_table(&src, &d, &|_, _| {}, &|| false, &lg).unwrap();
    assert_eq!(srv.requests().len(), n);
    // SHA256 が違う → 捨てる
    let d2 = temp_dir("gaia-local-fetch-bad");
    let bad = zahyou_net::TableSource { sha256: "0".repeat(64), ..src.clone() };
    let e = zahyou_net::fetch_table(&bad, &d2, &|_, _| {}, &|| false, &lg).unwrap_err();
    assert!(e.to_string().contains("SHA256"), "{e}");
    assert!(!d2.join(zahyou_net::gaia_local::FILE_NAME).exists());
    assert_eq!(zahyou_net::table_state(&d2).unwrap(), None);
    // まだ決まっていない(大きさ 0)
    let none = zahyou_net::TableSource { size: 0, ..src };
    assert!(zahyou_net::fetch_table(&none, &d2, &|_, _| {}, &|| false, &lg).is_err());
}

/// 本物の表で星表番号と位置を検索する速さを測る。環境変数 ZAHYOU_GAIA_TABLE に表のパスを入れたときだけ動く
/// (`cargo test -p zahyou-net --test gaia_local real_table -- --ignored --nocapture`)。
/// ZAHYOU_GAIA_NAMES にカンマ区切りで星表番号を入れると、それも検索する。
#[test]
#[ignore = "本物の表が要る(ZAHYOU_GAIA_TABLE)"]
fn real_table() {
    let Ok(path) = std::env::var("ZAHYOU_GAIA_TABLE") else {
        eprintln!("ZAHYOU_GAIA_TABLE が無いので飛ばす");
        return;
    };
    let t = std::time::Instant::now();
    let mut cat = LocalCatalog::open(Path::new(&path)).unwrap();
    println!("開く: {:.2} ms、星 {} 個", t.elapsed().as_secs_f64() * 1e3, cat.len());
    let mut names: Vec<String> = [
        "UCAC4 660-021020",
        "HIP 1",
        "HIP 32349",
        "TYC 1-1-1",
        "TYC 4619-1-1",
        "UCAC4 001-000001",
        "UCAC4 900-000001",
        "SAO 1",
        "SAO 258997",
        "XZ 1",
        "XZ 244437",
        "ZC 1",
        "R1158",
        "S93469",
        "X 9999",
        "TYC 3429-1530-0",
        "TYC 3152-866-1",
        "XZ 2262",
        "XZ 1272",
        "XZ 32222",
        "XZ 32226",
        "XZ 32995",
        "XZ 50486",
        "ZC 1601",
        "ZC 159",
        "ZC 1654",
        "ZC 3335",
        "ZC 3539",
        "SAO 9949",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    if let Ok(more) = std::env::var("ZAHYOU_GAIA_NAMES") {
        names.extend(more.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()));
    }
    for n in &names {
        let t = std::time::Instant::now();
        let r = parse_cat_name(n).map(|c| (cat.lookup(c).unwrap(), cat.no_position(c).unwrap()));
        let ms = t.elapsed().as_secs_f64() * 1e3;
        match r {
            Some((Some(s), _)) => {
                println!("{n:>20}: {:.6} {:+.6} 等級 {:?} {} pm {:?}({ms:.3} ms)", s.ra, s.dec, s.mag, s.source.label(), s.pm)
            }
            Some((None, true)) => println!("{n:>20}: 番号はあるが位置のデータが無い({ms:.3} ms)"),
            Some((None, false)) => println!("{n:>20}: 表に無い({ms:.3} ms)"),
            None => println!("{n:>20}: 星表番号の形ではない"),
        }
    }
    // IAU の星の固有名(オフライン、この表で)
    let d = temp_dir("gaia-local-real-names");
    for n in ["Sirius", "Vega", "Barnard's Star", "Proxima Centauri", "Pulcherrima", "Absolutno", "Mönch"] {
        let r = target::resolve_target_with(n, false, &d.join("cache.json"), Some(Path::new(&path)), &[], &[], &|_| {});
        match r {
            Ok(r) => println!("{n:>20}: {:.6} {:+.6} {}", r.ra, r.dec, r.note),
            Err(e) => println!("{n:>20}: {e}"),
        }
    }
    // 星表番号と位置をまとめて検索する速さ(UCAC4 の番号を順に、見つかった星のそばを nearest で)。
    // G ≤ gmax の Gaia の星なら、nearest は必ず何か(ふつうはその星)を返す
    let t = std::time::Instant::now();
    let (mut found, mut bright, mut near, mut near_bright) = (0u32, 0u32, 0u32, 0u32);
    for z in (1..=900u32).step_by(9) {
        for k in (1..=2000u32).step_by(200) {
            if let Some(s) = cat.lookup(CatName::Ucac4(z, k)).unwrap() {
                found += 1;
                let b = s.source.is_gaia() && s.mag.is_some_and(|m| m <= f64::from(cat.gmax));
                bright += u32::from(b);
                if cat.nearest(s.ra, s.dec, 5.0).unwrap().is_some() {
                    near += 1;
                    near_bright += u32::from(b);
                }
            }
        }
    }
    let ms = t.elapsed().as_secs_f64() * 1e3;
    println!(
        "UCAC4 1000 件を検索して {found} 件あり(G ≤ {} の Gaia の星 {bright})、そのそばを検索して {near} 件: 計 {ms:.1} ms(1 件 {:.3} ms)",
        cat.gmax,
        ms / 1000.0
    );
    assert_eq!(bright, near_bright);
}
