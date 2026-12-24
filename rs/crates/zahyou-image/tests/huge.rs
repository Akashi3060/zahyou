//! ヘッダーの数字だけが巨大なファイルや、小さいのに展開すると膨らむファイルで、落ちない・固まらないこと。
//!
//! メモリの確保の失敗はプロセスごと終わり、catch_unwind では受けられないので、ここのテストが 1 つでも
//! 確保してしまうと、テストの実行ファイルごと落ちる。どれも Err になり、すぐに返ることを確かめる。

mod common;

use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use common::*;
use zahyou_image::load_image_any;

/// 読ませて Err の文を返す。読めてしまったか、時間がかかりすぎたら失敗
fn must_fail(dir: &std::path::Path, name: &str, bytes: &[u8]) -> String {
    let p: PathBuf = dir.join(name);
    std::fs::write(&p, bytes).unwrap();
    let t = Instant::now();
    let e = match load_image_any(&p) {
        Ok(l) => panic!("{name}: 読めてしまった ({} × {})", l.data.width, l.data.height),
        Err(e) => e.to_string(),
    };
    assert!(t.elapsed() < Duration::from_secs(20), "{name}: {:?} かかった", t.elapsed());
    e
}

fn fits(cards: &[&str], data: usize) -> Vec<u8> {
    let mut b = Vec::new();
    for c in cards.iter().chain(&["END"]) {
        let mut c = c.as_bytes().to_vec();
        c.resize(80, b' ');
        b.extend(c);
    }
    b.resize(b.len().div_ceil(2880) * 2880, b' ');
    b.resize(b.len() + data.div_ceil(2880) * 2880, 0);
    b
}

#[test]
fn fits_axes() {
    let dir = tmpdir("huge-fits");
    let head = ["SIMPLE  =                    T", "BITPIX  =                    8"];
    let ax = |v: &[u64]| -> Vec<String> {
        let mut c = vec![format!("NAXIS   = {:>20}", v.len())];
        c.extend(v.iter().enumerate().map(|(i, n)| format!("NAXIS{:<3}= {n:>20}", i + 1)));
        c
    };
    let make = |axes: &[u64], extra: &[&str]| {
        let a = ax(axes);
        let mut c: Vec<&str> = head.to_vec();
        c.extend(a.iter().map(|s| s.as_str()));
        c.extend(extra);
        fits(&c, 0)
    };
    let big = u64::from(u32::MAX);
    for (i, axes) in [
        vec![200_000, 200_000, 0],
        vec![big, big, 0],
        vec![200_000, 200_000, 5, 0],
        vec![200_000, 200_000],
        vec![big, big],
        vec![big, big, big, big],
        vec![65536; 8],
        vec![0, 200_000],
        vec![200_000, 0],
        vec![0, 0],
    ]
    .iter()
    .enumerate()
    {
        must_fail(&dir, &format!("a{i}.fits"), &make(axes, &[]));
        must_fail(&dir, &format!("g{i}.fits"), &make(axes, &["GCOUNT  =                    0"]));
        must_fail(&dir, &format!("p{i}.fits"), &make(axes, &["PCOUNT  =                    0", "GCOUNT  =                    1"]));
    }
}

#[test]
fn compressed_fits_axes() {
    let dir = tmpdir("huge-tile");
    let primary = fits(&["SIMPLE  =                    T", "BITPIX  =                    8", "NAXIS   =                    0"], 0);
    for (i, z) in [vec![200_000u64, 200_000, 0], vec![65536; 8], vec![4_294_967_295, 4_294_967_295, 0], vec![200_000, 200_000]].iter().enumerate() {
        let mut cards: Vec<String> = [
            "XTENSION= 'BINTABLE'",
            "BITPIX  =                    8",
            "NAXIS   =                    2",
            "NAXIS1  =                    8",
            "NAXIS2  =                    1",
            "PCOUNT  =                   16",
            "GCOUNT  =                    1",
            "TFIELDS =                    1",
            "TTYPE1  = 'COMPRESSED_DATA'",
            "TFORM1  = '1PB(16)'",
            "ZIMAGE  =                    T",
            "ZCMPTYPE= 'RICE_1  '",
            "ZBITPIX =                   16",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        cards.push(format!("ZNAXIS  = {:>20}", z.len()));
        cards.extend(z.iter().enumerate().map(|(k, n)| format!("ZNAXIS{:<2}= {n:>20}", k + 1)));
        cards.extend(z.iter().enumerate().map(|(k, n)| format!("ZTILE{:<3}= {:>20}", k + 1, (*n).clamp(1, 2_000_000_000))));
        let c: Vec<&str> = cards.iter().map(|s| s.as_str()).collect();
        let mut b = primary.clone();
        b.extend(fits(&c, 24));
        must_fail(&dir, &format!("z{i}.fits"), &b);
    }
}

fn png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    let mut c = flate2::Crc::new();
    c.update(kind);
    c.update(data);
    out.extend(kind);
    out.extend(data);
    out.extend(c.sum().to_be_bytes());
}

fn zlib(data: &[u8]) -> Vec<u8> {
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    z.write_all(data).unwrap();
    z.finish().unwrap()
}

fn png(w: u32, h: u32, extra: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let mut b = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend(w.to_be_bytes());
    ihdr.extend(h.to_be_bytes());
    ihdr.extend([8, 2, 0, 0, 0]); // 8 bit の RGB
    png_chunk(&mut b, b"IHDR", &ihdr);
    for (k, d) in extra {
        png_chunk(&mut b, k, d);
    }
    png_chunk(&mut b, b"IDAT", &zlib(&[0; 64]));
    png_chunk(&mut b, b"IEND", &[]);
    b
}

#[test]
fn png_header_and_profile() {
    let dir = tmpdir("huge-png");
    must_fail(&dir, "size.png", &png(200_000, 200_000, &[]));
    must_fail(&dir, "size2.png", &png(0x7fff_ffff, 0x7fff_ffff, &[]));
    // 展開すると 600 MB になる色のプロファイル(ファイルは 3 MB ほど)
    let mut iccp = b"x\0\0".to_vec();
    iccp.extend(zlib(&vec![0u8; 600 << 20]));
    must_fail(&dir, "iccp.png", &png(32, 32, &[(b"iCCP", iccp)]));
}

fn jpeg_seg(b: &mut Vec<u8>, m: u8, d: &[u8]) {
    b.extend([0xFF, m]);
    b.extend((d.len() as u16 + 2).to_be_bytes());
    b.extend(d);
}

fn jpeg_head(sof: u8, w: u16, h: u16, nf: u8) -> Vec<u8> {
    let mut b = vec![0xFF, 0xD8];
    let mut q = vec![0u8];
    q.extend([1u8; 64]);
    jpeg_seg(&mut b, 0xDB, &q);
    let mut s = vec![8];
    s.extend(h.to_be_bytes());
    s.extend(w.to_be_bytes());
    s.push(nf);
    for i in 0..nf {
        s.extend([i + 1, 0x11, 0]);
    }
    jpeg_seg(&mut b, sof, &s);
    // DC・AC とも、1 bit の符号 0 が 1 つだけ(値 0)
    for t in [0x00u8, 0x10] {
        let mut h = vec![t];
        h.extend([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        jpeg_seg(&mut b, 0xC4, &h);
    }
    b
}

#[test]
fn jpeg_size_and_scans() {
    let dir = tmpdir("huge-jpeg");
    for (i, (w, h, nf)) in [(32768u16, 32768u16, 3u8), (65535, 65535, 3), (65535, 65535, 1), (32768, 32768, 4)].into_iter().enumerate() {
        for sof in [0xC0u8, 0xC2] {
            let mut b = jpeg_head(sof, w, h, nf);
            let mut s = vec![nf];
            for k in 0..nf {
                s.extend([k + 1, 0]);
            }
            s.extend(if sof == 0xC0 { [0, 63, 0] } else { [0, 0, 0] });
            jpeg_seg(&mut b, 0xDA, &s);
            b.extend([0xFF, 0xD9]);
            must_fail(&dir, &format!("j{i}-{sof:x}.jpg"), &b);
        }
    }
    // 走査が 3 万個のプログレッシブ
    let mut b = jpeg_head(0xC2, 2048, 2048, 1);
    jpeg_seg(&mut b, 0xDA, &[1, 1, 0, 0, 0, 0]);
    b.extend(vec![0u8; 2048 * 2048 / 64 / 8 + 1]);
    for _ in 0..30_000 {
        jpeg_seg(&mut b, 0xDA, &[1, 1, 0, 1, 63, 0]);
    }
    b.extend([0xFF, 0xD9]);
    must_fail(&dir, "scans.jpg", &b);
}

/// 値が 1 つか 2 つのタグだけの TIFF(リトルエンディアン)
fn tiff(tags: &[(u16, u32)], data: usize) -> Vec<u8> {
    let mut b = b"II*\0".to_vec();
    b.extend(8u32.to_le_bytes());
    b.extend((tags.len() as u16).to_le_bytes());
    for &(t, v) in tags {
        b.extend(t.to_le_bytes());
        b.extend(4u16.to_le_bytes()); // LONG
        b.extend(1u32.to_le_bytes());
        b.extend(v.to_le_bytes());
    }
    b.extend(0u32.to_le_bytes());
    b.resize(b.len() + data, 0);
    b
}

#[test]
fn tiff_tiles() {
    let dir = tmpdir("huge-tiff");
    let base = |w: u32, h: u32, bits: u32| vec![(256u16, w), (257, h), (258, bits), (259, 1), (262, 1), (277, 1)];
    let mut n = 0;
    let mut fail = |mut tags: Vec<(u16, u32)>, extra: &[(u16, u32)], data: usize| {
        tags.extend(extra);
        tags.sort();
        n += 1;
        must_fail(&dir, &format!("t{n}.tif"), &tiff(&tags, data));
    };
    // タイルの幅だけが巨大
    fail(base(100, 100, 8), &[(322, u32::MAX), (323, 100), (324, 200), (325, 10_000)], 20_000);
    fail(base(100, 100, 32), &[(317, 3), (339, 3), (322, u32::MAX), (323, 100), (324, 200), (325, 10_000)], 20_000);
    // 画像の大きさだけが巨大(1 bit は 1 バイトに直すと 8 倍)
    fail(base(180_000, 180_000, 1), &[(273, 200), (278, 180_000), (279, 10_000)], 20_000);
    fail(base(60_000, 60_000, 16), &[(273, 200), (278, 60_000), (279, 10_000)], 20_000);
    fail(base(u32::MAX, u32::MAX, 8), &[(273, 200), (278, u32::MAX), (279, 10_000)], 20_000);
}

/// 画像でないファイルは、先頭だけ見て断る(拡張子が何でも)
#[test]
fn not_an_image() {
    let dir = tmpdir("huge-other");
    for name in ["movie.mp4", "x.fits", "x.png", "x"] {
        must_fail(&dir, name, &vec![0x42u8; 1 << 20]);
        must_fail(&dir, name, b"");
        must_fail(&dir, name, b"\x89P");
    }
}
