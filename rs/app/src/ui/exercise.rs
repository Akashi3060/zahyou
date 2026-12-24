//! 画面を自動で操作して、エラー・固まり・異常終了を探す(開発用)。
//!
//!   zahyou.exe --exercise [--seconds 45] [--steps 1000000] [--seed 1] [--runs 8] [--index-dir <フォルダー>] [--out 結果.txt]
//!
//! `--seconds` か `--steps` の早いほうで終わる。広く試すには `--runs`(並べる数)と `--seed` を変える。
//!
//! ウィンドウは出さない。マウス・キー・入力欄・ボタン・ウィンドウの大きさ・画面の倍率を乱数で動かし、変わった入力
//! (NaN・とても長い文字列・壊れた画像・変な WCS の図)も混ぜる。
//!
//! 受け止められない異常(メモリーの確保の失敗・スタックの使い切り)と固まりも見つけられるように、操作するのは
//! 子のプロセスで、親は子の終わり方と「いま何をしているか」のファイルを見る。子の設定・記憶・errors.log・ダウンロード先は
//! 一時フォルダーの中で、通信はどこにもつながらないプロキシへ向ける(サーバーに問い合わせない)。
//! ダイアログは `Options::fake` の答えに置き換える。panic は errors.log(ui/errors.rs)で数える。

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2, pos2, vec2};

use super::app::{Action, Options, TopTab, ZahyouApp};
use super::bridge::{self, FigureOut, ResultView};
use super::cli::{arg_value, has};
use super::figure::Tool;
use super::settings::{Mode, ResultTab, Solve};

/// 同じことをこれより長くしていたら固まったとみる
const HANG_S: u64 = 180;
/// 1 フレームがこれより長ければ SLOW と書く(デバッグ版では遅いので、リリース版で見る)
const SLOW_MS: f64 = 1000.0;

/// 決まった擬似乱数(xorshift64*)
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn next(&mut self) -> u64 {
        let x = &mut self.0;
        *x ^= *x >> 12;
        *x ^= *x << 25;
        *x ^= *x >> 27;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// 0 以上 n 未満
    fn below(&mut self, n: usize) -> usize {
        ((self.next() >> 32) as usize) % n.max(1)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.below(v.len())]
    }
}

/// 入力欄に入れる変わった文字列
fn odd_text(r: &mut Rng) -> String {
    let fixed = [
        "", " ", "0", "-0", "-1", "1e308", "-1e308", "1e-320", "nan", "inf", "-inf", "NaN", "５．０", "１２３", "99999999999999999999999",
        "04h 07m 38.877s", "24h 60m 60s", "-00h 00m 00s", "+90d 00m 00s", "-90 0 0", "91", "+41d 59m", "361", "0x10", "1,5", "1:2:3:4:5", ":", "::",
        "h", "dms", "°′″", "12°", "é", "👨‍👩‍👧‍👦", "日本語の名前", "UCAC4 660-021020", "UCAC4 999-999999", "UCAC4 0-0", "UCAC4 -", "HIP 0", "HIP -1", "HIP 99999999999",
        "R1234", "S98765", "X12345", "TYC 1-1-1", "TYC 9999-99999-9", "TYC --", "SAO", "Sirius", "ＳＩＲＩＵＳ", "α Cen B", "M31", "'; DROP TABLE", "%s%n", "..\\..\\x",
        "a\nb", "\u{0}", "\u{FEFF}", "\u{202E}abc", "e\u{301}", "ｶﾀｶﾅ",
    ];
    match r.below(12) {
        0 => "長い文字列".repeat(1 + r.below(4000)),
        1 => (0..r.below(40)).map(|_| char::from_u32(r.next() as u32 % 0x11_0000).unwrap_or('□')).collect(),
        2 => format!("{}", f64::from_bits(r.next())),
        3 => format!("{:.3}", r.range(-400.0, 400.0)),
        _ => (*r.pick(&fixed)).to_string(),
    }
}

/// 図の元になる変わった WCS
fn odd_wcs(r: &mut Rng, w: usize, h: usize) -> zahyou_wcs::Wcs {
    let ra = *r.pick(&[0.0, 0.0001, 359.9999, 61.9, 180.0, 270.0]);
    let dec = *r.pick(&[0.0, 41.97, 90.0, -90.0, 89.9999, -89.999, 60.0]);
    let s = 10f64.powf(r.range(-4.0, 5.5)) / 3600.0;
    let t = r.range(0.0, std::f64::consts::TAU);
    let p = if r.below(2) == 0 { 1.0 } else { -1.0 };
    let mut cd = [[-s * t.cos(), s * p * t.sin()], [s * t.sin(), s * p * t.cos()]];
    let mut crpix = [(w as f64 - 1.0) / 2.0, (h as f64 - 1.0) / 2.0];
    match r.below(14) {
        0 => cd[0][0] = f64::NAN,
        1 => cd = [[0.0; 2]; 2],
        2 => cd = [[s, s], [s, s]],
        3 => cd[1][1] *= 1e6,
        4 => crpix = [r.range(-1e9, 1e9), r.range(-1e9, 1e9)],
        5 => crpix = [f64::INFINITY, 0.0],
        _ => {}
    }
    let sip = (r.below(3) == 0).then(|| {
        let amp = 10f64.powf(r.range(-12.0, 2.0));
        let mut a = vec![0.0; 16];
        let mut b = vec![0.0; 16];
        for (i, j) in [(2usize, 0usize), (1, 1), (0, 2), (3, 0), (0, 3)] {
            a[i * 4 + j] = r.range(-amp, amp);
            b[i * 4 + j] = r.range(-amp, amp);
        }
        zahyou_wcs::Sip::new(3, a, b).ok()
    });
    zahyou_wcs::Wcs::new(zahyou_wcs::radec_to_xyz(ra, dec), crpix, cd, sip.flatten())
}

/// 変わった大きさ・WCS の図 2 枚(作れなければその図は無し)
fn odd_result(r: &mut Rng) -> ResultView {
    let (w, h) = *r.pick(&[(5usize, 5usize), (16, 3000), (3000, 16), (640, 480), (640, 480), (1, 1), (2, 200), (2400, 1600)]);
    let data: Vec<f32> = match r.below(5) {
        0 => vec![0.0; w * h],
        1 => (0..w * h).map(|i| if i % 7 == 0 { f32::NAN } else { i as f32 }).collect(),
        2 => (0..w * h).map(|i| if i % 5 == 0 { f32::MAX } else { f32::MIN }).collect(),
        _ => (0..w * h).map(|_| (1000.0 + r.range(-30.0, 30.0)) as f32).collect(),
    };
    let mut v = ResultView { solved: true, status: "exercise".into(), ..Default::default() };
    let Some(img) = zahyou_image::Image2D::new(w, h, data) else { return v };
    let wcs = odd_wcs(r, w, h);
    let c = wcs.pix_to_radec(w as f64 / 2.0, h as f64 / 2.0);
    let target = match r.below(4) {
        0 => None,
        1 => Some((r.range(0.0, 360.0), r.range(-90.0, 90.0))),
        2 => Some((f64::NAN, 0.0)),
        _ => Some((c.0 + 0.001, c.1)),
    };
    let marks: Vec<zahyou_image::Source> = (0..r.below(50))
        .map(|_| zahyou_image::Source { x: r.range(-10.0, w as f64 + 10.0), y: r.range(-10.0, h as f64 + 10.0), flux: 1.0, peak: 1.0, area: 4, elong: 1.0, fwhm: r.range(0.0, 50.0), snr: 5.0 })
        .collect();
    let flip = r.below(2) == 0;
    let figs = [zahyou_plot::figure_original(&img, &wcs, &marks, target, flip, true).ok(), zahyou_plot::figure_north_up(&img, &wcs, target).ok()];
    v.figures = figs.into_iter().flatten().map(|f| FigureOut { scene: Arc::new(bridge::figure_to_scene(&f)), source: Arc::new(f) }).collect();
    v
}

/// 解析させる画像(ふつう・雑音だけ・細長い・一様・壊れている・無い)を作る
fn make_images(dir: &Path, r: &mut Rng) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut png = |name: &str, w: u32, h: u32, f: &mut dyn FnMut(u32, u32) -> u8| {
        let p = dir.join(name);
        let buf: Vec<u8> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| f(x, y)).collect();
        if image::save_buffer(&p, &buf, w, h, image::ExtendedColorType::L8).is_ok() {
            out.push(p);
        }
    };
    let stars: Vec<(f64, f64, f64)> = (0..60).map(|_| (r.range(0.0, 640.0), r.range(0.0, 480.0), r.range(20.0, 200.0))).collect();
    png("星.png", 640, 480, &mut |x, y| {
        let mut v = 10.0;
        for &(sx, sy, a) in &stars {
            let d2 = (x as f64 - sx).powi(2) + (y as f64 - sy).powi(2);
            if d2 < 60.0 {
                v += a * (-d2 / 4.0).exp();
            }
        }
        v.min(255.0) as u8
    });
    png("noise.png", 300, 200, &mut |_, _| (r.next() >> 56) as u8);
    png("thin.png", 4000, 17, &mut |x, y| ((x * 7919 + y * 104_729) % 251) as u8);
    png("flat.png", 64, 64, &mut |_, _| 7);
    png("tiny.png", 3, 3, &mut |x, _| x as u8);
    png("checker 👨‍👩‍👧.png", 512, 512, &mut |x, y| if (x + y) % 2 == 0 { 255 } else { 0 });
    let broken = dir.join("broken.fits");
    let _ = std::fs::write(&broken, "SIMPLE  =                    T / not a FITS file");
    out.push(broken);
    let empty = dir.join("empty.jpg");
    let _ = std::fs::write(&empty, b"");
    out.push(empty);
    out.push(dir.join("ありません.fits"));
    out.push(dir.to_path_buf());
    out
}

struct Rig {
    ctx: egui::Context,
    app: ZahyouApp,
    size: Vec2,
    ppp: f32,
    pointer: Pos2,
    t0: Instant,
    now: PathBuf,
    report: Vec<String>,
}

impl Rig {
    /// いましていることを書く(親が、異常終了と固まりのときに読む)
    fn note(&self, what: &str) {
        let _ = std::fs::write(&self.now, what);
    }

    fn frame(&mut self, events: Vec<Event>, dropped: Option<PathBuf>, what: &str) {
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            max_texture_side: Some(8192),
            time: Some(self.t0.elapsed().as_secs_f64()),
            focused: true,
            events,
            ..Default::default()
        };
        if let Some(p) = dropped {
            input.dropped_files.push(egui::DroppedFile { path: Some(p), ..Default::default() });
        }
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(self.ppp);
        let app = &mut self.app;
        let t = Instant::now();
        let out = self.ctx.run(input, |ctx| app.frame(ctx));
        // 画面に描くときの三角形に分ける処理も通す(ふだんは eframe が行う。ここの panic は update の外 = 受け止められない)
        let shapes = out.shapes.len();
        let ctx = self.ctx.clone();
        let r = super::worker::guarded(|| ctx.tessellate(out.shapes, out.pixels_per_point).iter().map(|p| match &p.primitive {
            egui::epaint::Primitive::Mesh(m) => m.vertices.len(),
            _ => 0,
        }).sum::<usize>());
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        match r {
            Ok(n) if n > 5_000_000 => self.report.push(format!("HEAVY {n} vertices, {shapes} shapes: {what}")),
            Ok(_) => {}
            Err((m, d)) => self.report.push(format!("PANIC while tessellating: {m} {} : {what}", d.join(" "))),
        }
        if ms > SLOW_MS {
            self.report.push(format!("SLOW {ms:.0} ms ({shapes} shapes): {what}"));
        }
    }

    fn step(&mut self, r: &mut Rng, images: &[PathBuf], work: &Path, index_dir: Option<&str>) {
        let at = |s: Vec2, r: &mut Rng| pos2(r.range(-5.0, s.x as f64 + 5.0) as f32, r.range(-5.0, s.y as f64 + 5.0) as f32);
        let btn = |p: Pos2, b: PointerButton, pressed: bool| Event::PointerButton { pos: p, button: b, pressed, modifiers: Modifiers::NONE };
        let op = r.below(100);
        let what = format!("op {op}, tab {:?}/{:?}, size {:?} x{}, busy {}", self.app.tab, self.app.out_tab, self.size, self.ppp, self.app.busy);
        self.note(&what);
        match op {
            0..=29 => {
                // クリック(ときどき右・二度押し)
                let p = at(self.size, r);
                self.pointer = p;
                let b = if r.below(10) == 0 { PointerButton::Secondary } else { PointerButton::Primary };
                self.frame(vec![Event::PointerMoved(p)], None, &what);
                for _ in 0..1 + r.below(2) {
                    self.frame(vec![btn(p, b, true)], None, &what);
                    self.frame(vec![btn(p, b, false)], None, &what);
                }
            }
            30..=39 => {
                // ドラッグ(ウィンドウの外へ出ることもある)
                let (a, b) = (at(self.size, r), at(self.size * 3.0, r) - self.size);
                self.frame(vec![Event::PointerMoved(a)], None, &what);
                self.frame(vec![btn(a, PointerButton::Primary, true)], None, &what);
                for k in 1..=4 {
                    self.frame(vec![Event::PointerMoved(a + (b - a) * (k as f32 / 4.0))], None, &what);
                }
                self.frame(vec![btn(b, PointerButton::Primary, false)], None, &what);
                if r.below(4) == 0 {
                    self.frame(vec![Event::PointerGone], None, &what);
                }
            }
            40..=49 => {
                // ホイール・ピンチ
                let p = at(self.size, r);
                let delta = vec2(0.0, *r.pick(&[1.0f32, -1.0, 50.0, -50.0, 1e4, -1e4, 1e7]));
                let ev = if r.below(3) == 0 {
                    Event::Zoom(*r.pick(&[0.5f32, 2.0, 1.1, 0.9, 0.01, 100.0]))
                } else {
                    Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta, modifiers: Modifiers::NONE }
                };
                for _ in 0..1 + r.below(6) {
                    self.frame(vec![Event::PointerMoved(p), ev.clone()], None, &what);
                }
            }
            50..=59 => {
                // 文字とキー
                let k = *r.pick(&[Key::Tab, Key::Enter, Key::Escape, Key::Backspace, Key::Delete, Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown, Key::Home, Key::End, Key::Space, Key::A, Key::Z, Key::X]);
                let m = *r.pick(&[Modifiers::NONE, Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT, Modifiers::COMMAND]);
                let t = odd_text(r);
                let txt = if r.below(2) == 0 { Event::Text(t) } else { Event::Paste(t) };
                self.frame(vec![txt], None, &what);
                self.frame(vec![Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: m }], None, &what);
                self.frame(vec![Event::Key { key: k, physical_key: None, pressed: false, repeat: false, modifiers: m }], None, &what);
            }
            60..=66 => {
                // 欄の値をまとめて変える
                let (a, b, c, d, e, f, g) = (odd_text(r), odd_text(r), odd_text(r), odd_text(r), odd_text(r), odd_text(r), odd_text(r));
                let s = &mut self.app.s;
                (s.name, s.ra, s.dec, s.focal, s.radius, s.sensor) = (a, b, c, d, e, f);
                if r.below(2) == 0 {
                    s.radius = "5".into();
                }
                s.t_offline = if r.below(2) == 0 { g } else { "2".into() };
                s.mode = *r.pick(&[Mode::StarName, Mode::Coords, Mode::None]);
                s.hint = r.below(2) == 0;
                s.marks = r.below(2) == 0;
                s.ignore = r.below(2) == 0;
                s.image = r.pick(images).display().to_string();
                self.frame(vec![], None, &what);
            }
            67..=73 => {
                self.size = *r.pick(&[vec2(1180.0, 780.0), vec2(1180.0, 780.0), vec2(1000.0, 660.0), vec2(0.0, 0.0), vec2(1.0, 1.0), vec2(300.0, 200.0), vec2(7680.0, 200.0), vec2(200.0, 4320.0), vec2(3840.0, 2160.0)]);
                self.ppp = *r.pick(&[1.0f32, 1.0, 1.25, 1.5, 2.0, 0.5, 4.0]);
                self.frame(vec![], None, &what);
                self.frame(vec![], None, &what);
            }
            74..=81 => {
                self.app.tab = *r.pick(&[TopTab::Run, TopTab::Run, TopTab::Env, TopTab::Help]);
                self.app.out_tab = *r.pick(&[ResultTab::Orig, ResultTab::NorthUp, ResultTab::Log]);
                self.frame(vec![], None, &what);
            }
            82..=86 => {
                // 変わった WCS の図を出す
                self.app.tab = TopTab::Run;
                let v = odd_result(r);
                self.app.show_result(v);
                self.app.out_tab = *r.pick(&[ResultTab::Orig, ResultTab::NorthUp]);
                self.frame(vec![], None, &what);
                self.frame(vec![], None, &what);
                for f in self.app.figs.iter_mut().flatten() {
                    f.tool = *r.pick(&[Tool::None, Tool::Pan, Tool::Zoom, Tool::Zoom]);
                    if r.below(2) == 0 {
                        let c = [r.range(-1e4, 1e4), r.range(-1e4, 1e4)];
                        let w = 10f64.powf(r.range(-3.0, 7.0));
                        f.set_view(c[0], c[0] + w, c[1], c[1] + w * r.range(0.1, 3.0));
                    }
                }
                self.frame(vec![], None, &what);
                // 図の上で、小さい四角のドラッグ(拡大)をくり返す
                for _ in 0..r.below(12) {
                    let a = pos2(self.size.x * r.range(0.45, 0.95) as f32, self.size.y * r.range(0.25, 0.85) as f32);
                    let b = a + vec2(r.range(-60.0, 60.0) as f32, r.range(-60.0, 60.0) as f32);
                    self.frame(vec![Event::PointerMoved(a)], None, &what);
                    self.frame(vec![btn(a, PointerButton::Primary, true)], None, &what);
                    self.frame(vec![Event::PointerMoved(a + (b - a) * 0.5)], None, &what);
                    self.frame(vec![Event::PointerMoved(b)], None, &what);
                    self.frame(vec![btn(b, PointerButton::Primary, false)], None, &what);
                    self.frame(vec![], None, &what);
                }
            }
            87..=96 => {
                // ボタンの処理を直に頼む
                let a = r.pick(&[
                    Action::ChooseImage,
                    Action::StartAnalysis,
                    Action::StartAnalysis,
                    Action::StartAnalysis,
                    Action::SaveFigure(0),
                    Action::SaveFigure(1),
                    Action::ChooseIndexDir,
                    Action::Survey,
                    Action::Recommend,
                    Action::DownloadRecommended,
                    Action::DownloadIndex,
                    Action::DownloadGaiaTable,
                    Action::PrepareAll,
                    Action::CheckUpdate,
                    Action::ApplyUpdate,
                ])
                .clone();
                let what = format!("{a:?}: {what}\nimage {}\nfields {:?}", self.app.s.image, self.app.s);
                self.note(&what);
                // 本物のインデックスファイルの置き場所を使うのは解析だけ。ダウンロードは一時フォルダーへ(どのみちつながらない)
                let real = matches!(a, Action::StartAnalysis) && r.below(3) > 0;
                self.app.s.indexdir = match index_dir {
                    Some(d) if real => d.to_string(),
                    _ => work.join("index").display().to_string(),
                };
                self.app.s.solve = *r.pick(&[Solve::Offline, Solve::Offline, Solve::Auto, Solve::Online]);
                self.app.opts.fake = Some(super::app::Fake {
                    yes: r.below(2) == 0,
                    path: match a {
                        Action::ChooseImage => Some(r.pick(images).clone()),
                        Action::ChooseIndexDir => Some(work.join("index")),
                        Action::SaveFigure(_) => Some(if r.below(5) == 0 { work.join("no such folder").join("x.png") } else { work.join("saved 図.png") }),
                        _ => None,
                    },
                });
                self.app.request(a);
                self.frame(vec![], None, &what);
                // 半分は終わるまで少し待つ、残りは動いている間に次の操作をする
                if r.below(2) == 0 {
                    let t = Instant::now();
                    while self.app.busy && t.elapsed() < Duration::from_secs(4) {
                        self.frame(vec![], None, &what);
                        std::thread::sleep(Duration::from_millis(20));
                    }
                }
            }
            97 => {
                self.app.cancel();
                self.frame(vec![], None, &what);
            }
            98 => {
                let l = if self.app.s.lang == zahyou_i18n::Lang::Ja { zahyou_i18n::Lang::En } else { zahyou_i18n::Lang::Ja };
                self.app.set_lang(l);
                self.app.toggle_theme();
                self.frame(vec![], None, &what);
            }
            _ => {
                let p = r.pick(images).clone();
                self.frame(vec![], Some(p), &what);
            }
        }
        // 長い解析を止める(固まりと区別するため、止まるまでを見る)
        if self.app.busy && r.below(40) == 0 {
            self.app.cancel();
        }
    }
}

/// 子のプロセス: 操作して、見つけたことを report.txt に書く
fn child(args: &[String]) -> i32 {
    let Some(work) = arg_value(args, "--exercise-child").map(PathBuf::from) else { return 2 };
    let num = |k: &str, d: u64| arg_value(args, k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (seed, steps, seconds) = (num("--seed", 1), num("--steps", 1_000_000), num("--seconds", 45));
    let index_dir = arg_value(args, "--index-dir");
    let mut r = Rng::new(seed);
    let images = make_images(&work, &mut r);
    let ctx = egui::Context::default();
    let (defs, fonts) = super::fonts::build();
    ctx.set_fonts(defs);
    super::style::apply(&ctx);
    let opts = Options { headless: true, no_startup_checks: true, ..Default::default() };
    let mut app = ZahyouApp::new(&ctx, fonts, opts);
    app.s.update_auto = false;
    let mut rig = Rig {
        ctx,
        app,
        size: vec2(1180.0, 780.0),
        ppp: 1.0,
        pointer: Pos2::ZERO,
        t0: Instant::now(),
        now: work.join("now.txt"),
        report: Vec::new(),
    };
    let mut done = 0;
    while done < steps && rig.t0.elapsed().as_secs() < seconds {
        rig.step(&mut r, &images, &work, index_dir.as_deref());
        done += 1;
    }
    let _ = std::fs::write(work.join("steps.txt"), done.to_string());
    // 動いている処理が、中止で終わること
    rig.note("waiting for the worker after cancel");
    let t = Instant::now();
    while rig.app.busy && t.elapsed().as_secs() < HANG_S {
        rig.app.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        rig.frame(vec![], None, "end");
        std::thread::sleep(Duration::from_millis(20));
    }
    if rig.app.busy {
        rig.report.push("HANG: the worker does not stop after cancel".into());
    }
    let _ = std::fs::write(work.join("report.txt"), rig.report.join("\n"));
    0
}

/// 親のプロセス: 子を `--runs` 個並べて動かし、結果をまとめる
pub fn run(args: &[String]) -> i32 {
    if has(args, "--exercise-child") {
        return child(args);
    }
    let num = |k: &str, d: u64| arg_value(args, k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (seed, runs) = (num("--seed", 1), num("--runs", 8).clamp(1, 64));
    let base = std::env::temp_dir().join(format!("zahyou-exercise-{}", std::process::id()));
    let mut kids = Vec::new();
    let Ok(exe) = std::env::current_exe() else { return 2 };
    for k in 0..runs {
        let work = base.join(format!("{}", seed + k));
        if std::fs::create_dir_all(work.join("index")).is_err() {
            return 2;
        }
        let mut c = std::process::Command::new(&exe);
        c.arg("--exercise-child").arg(&work).args(["--seed", &(seed + k).to_string()]);
        for key in ["--steps", "--seconds", "--index-dir"] {
            if let Some(v) = arg_value(args, key) {
                c.args([key, &v]);
            }
        }
        // 利用者の設定・記憶に触れない。通信はどこにもつながらない所へ
        c.env("ZAHYOU_SETTINGS", work.join("gui.json")).env("ZAHYOU_CACHE", work.join("cache.json")).env("LOCALAPPDATA", &work);
        for p in ["ALL_PROXY", "HTTPS_PROXY", "HTTP_PROXY"] {
            c.env(p, "http://127.0.0.1:9");
        }
        c.env_remove("NO_PROXY");
        let err = std::fs::File::create(work.join("stderr.txt")).map(std::process::Stdio::from).unwrap_or(std::process::Stdio::null());
        c.stdout(std::process::Stdio::null()).stderr(err);
        match c.spawn() {
            Ok(p) => kids.push((seed + k, work, p, None::<String>)),
            Err(e) => {
                eprintln!("{e}");
                return 2;
            }
        }
    }
    // 終わるのを待つ。「いましていること」が長く変わらなければ固まったとみて止める
    loop {
        let mut left = 0;
        for (_, work, p, end) in kids.iter_mut().filter(|k| k.3.is_none()) {
            let now = work.join("now.txt");
            match p.try_wait() {
                Ok(Some(s)) if s.success() => *end = Some(String::new()),
                Ok(Some(s)) => *end = Some(format!("CRASH ({s}) while: {}", std::fs::read_to_string(&now).unwrap_or_default())),
                _ => {
                    let idle = std::fs::metadata(&now).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).unwrap_or_default();
                    if idle.as_secs() > HANG_S + 30 {
                        let _ = p.kill();
                        *end = Some(format!("HANG while: {}", std::fs::read_to_string(&now).unwrap_or_default()));
                    } else {
                        left += 1;
                    }
                }
            }
        }
        if left == 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    let mut text = String::new();
    let mut bad = 0;
    for (s, work, _, end) in &kids {
        let mut lines = vec![];
        if let Some(e) = end.as_deref().filter(|e| !e.is_empty()) {
            lines.push(e.to_string());
        }
        lines.extend(std::fs::read_to_string(work.join("report.txt")).unwrap_or_default().lines().map(String::from));
        let log = std::fs::read_to_string(work.join("errors.log")).unwrap_or_default();
        lines.extend(log.split("==== ").filter(|e| !e.trim().is_empty()).map(|e| format!("ERROR {}", e.trim())));
        bad += lines.len();
        let steps = std::fs::read_to_string(work.join("steps.txt")).unwrap_or_else(|_| "?".into());
        text += &format!("== seed {s}: {steps} steps, {} ==\n{}\n", if lines.is_empty() { "ok".into() } else { format!("{} found", lines.len()) }, lines.join("\n"));
    }
    text += &format!("{runs} runs, {bad} found. Files: {}\n", base.display());
    println!("{text}");
    if let Some(p) = arg_value(args, "--out") {
        let _ = std::fs::write(p, &text);
    }
    if bad == 0 {
        let _ = std::fs::remove_dir_all(&base);
        0
    } else {
        1
    }
}
