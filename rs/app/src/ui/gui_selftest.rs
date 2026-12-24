//! 画面の自己診断(Python 版 selftest の画面の項目)。ウィンドウを出さずに egui を回して確かめる。
//!
//!   zahyou.exe --selftest <画像> [--online|--offline] [--out f]
//!
//! 画面を組み立て、解析を 2 回(目標あり・完全ブラインド)通し、API キーの欄(値は出さない)・3 つの数字・図・ログ・
//! ステータスバー・部品のはみ出し・下のバー・配色の切り替えを見る。利用者の設定(gui.json)には書かない。

use std::path::Path;
use std::time::{Duration, Instant};

use eframe::egui::{self, Pos2, RawInput, Rect, vec2};
use zahyou_i18n::{tr, trf};

use super::app::{Options, TopTab, ZahyouApp};
use super::fonts;
use super::settings::{Mode, Solve};
use super::theme::ThemeName;

/// 1 項目 (名前, 通ったか, 補足)
pub type Row = (String, bool, String);

struct Rig {
    ctx: egui::Context,
    app: ZahyouApp,
    size: egui::Vec2,
}

impl Rig {
    fn frame(&mut self) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            max_texture_side: Some(8192),
            ..Default::default()
        };
        let app = &mut self.app;
        let _ = self.ctx.run(input, |ctx| app.frame(ctx));
    }
    /// until が真になるか seconds が過ぎるまで回す
    fn pump(&mut self, seconds: f64, until: impl Fn(&ZahyouApp) -> bool) -> bool {
        let t0 = Instant::now();
        while t0.elapsed().as_secs_f64() < seconds {
            self.frame();
            if until(&self.app) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        false
    }
}

/// 画面の自己診断(画面の項目だけ。解析そのものの項目は pipeline モジュールの selftest_rows)。
/// 画面からも解析を 1 回通して、数字・図・ステータスバーが画面に届くことを見る。
pub fn run(image: &Path, target: &str, force: Option<Solve>, debug_wcs: Option<std::path::PathBuf>) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    let mut check = |name: &str, ok: bool, msg: String| out.push((name.to_string(), ok, msg));
    let ctx = egui::Context::default();
    let (defs, report) = fonts::build();
    ctx.set_fonts(defs);
    super::style::apply(&ctx);
    let opts = Options { headless: true, debug_wcs, no_startup_checks: false, no_save: true, ..Default::default() };
    let app = ZahyouApp::new(&ctx, report, opts);
    let mut rig = Rig { ctx, app, size: vec2(1180.0, 780.0) };
    rig.frame();
    check(tr("画面が組み立てられる", "The window is built"), true, String::new());
    check(tr("日本語のフォントを読める", "A Japanese font can be loaded"), rig.app.fonts.ui.is_some(), rig.app.fonts.summary());
    // ［解析］の枠の API キーの欄(値は出さない。長さと既定のキーとの一致だけ)
    let (ok, msg) = super::run_tab::api_key_selftest(&rig.app);
    check(tr("API キーの欄がある", "The API key field exists"), ok, msg);

    let surveyed = rig.pump(120.0, |a| a.env_state.is_some());
    let ready = rig.app.env_state.as_ref().is_some_and(|s| s.ready);
    check(tr("準備タブの表が埋まる", "The Setup tab table is filled in"), surveyed && rig.app.env_rows[2].0.is_some(), rig.app.lbl_env.clone());

    if image.exists() {
        rig.app.s.image = image.display().to_string();
        rig.app.s.mode = Mode::StarName;
        rig.app.s.name = target.to_string();
        rig.app.s.solve = force.unwrap_or(if ready { Solve::Offline } else { Solve::Auto });
        rig.frame();
        let t0 = Instant::now();
        rig.app.start_analysis(None);
        // 始める前に断られた(「オンラインのみ」なのに API キーが無いなど)ときは、その知らせを補足に出す
        let refused = (!rig.app.busy).then(|| rig.app.dialogs.last().cloned().unwrap_or_default());
        let done = rig.pump(420.0, |a| !a.busy);
        rig.pump(0.3, |_| false);
        let a = &rig.app;
        let shown = a.vals.iter().all(|v| v != "—" && !v.is_empty());
        check(
            tr("画面から解析を通せる", "An analysis can be run from the window"),
            refused.is_none() && done && shown,
            match &refused {
                Some(m) => trf!("始められませんでした: {}", "Could not start: {}", m.replace('\n', " ")),
                None => trf!(
                    "{:.1} 秒 / {} / {} / {}",
                    "{:.1} s / {} / {} / {}",
                    t0.elapsed().as_secs_f64(),
                    a.vals[0],
                    a.vals[1],
                    a.vals[2]
                ),
            },
        );
        let n = a.figs.iter().filter(|f| f.is_some()).count();
        check(tr("図が 2 枚貼られる", "Two figures are placed"), n == 2, trf!("{n} 枚", "{n} figures"));
        check(
            tr("結果がステータスバーに残る", "The result stays in the status bar"),
            a.status.contains(tr("解析できました", "Analysis finished")),
            format!("{:?}", a.status),
        );
        // 図を描けること(両方のタブを表示してみる。テクスチャの段階づくり・タイル分け)
        let r = super::worker::guarded(|| {
            for t in [super::settings::ResultTab::Orig, super::settings::ResultTab::NorthUp] {
                rig.app.out_tab = t;
                rig.frame();
                rig.frame();
            }
        });
        check(tr("図を表示できる", "The figures can be displayed"), r.is_ok(), r.err().map(|e| e.0).unwrap_or_default());
    } else {
        check(tr("画像がある", "The image exists"), false, image.display().to_string());
    }

    // --- 部品がウィンドウの中・枠の中にあること(いちばん小さいウィンドウでも) ---
    let mut outside = Vec::new();
    let mut over = Vec::new();
    for size in [vec2(1180.0, 780.0), vec2(1000.0, 660.0)] {
        rig.size = size;
        for tab in [TopTab::Run, TopTab::Env, TopTab::Help] {
            rig.app.tab = tab;
            // ［解析］の左の列はスクロールする。小さいウィンドウで下に隠れる欄(API キー)も、いちばん下まで送ればウィンドウに入るかを見る
            rig.app.scroll_left_end = tab == TopTab::Run;
            rig.frame();
            rig.frame();
            let win = Rect::from_min_size(Pos2::ZERO, size);
            for p in &rig.app.placed {
                if !win.expand(1.0).contains_rect(p.rect) {
                    outside.push(format!("{} ({:.0}x{:.0})", p.name, size.x, size.y));
                }
                if p.frame.is_positive() && !p.frame.expand(1.0).contains_rect(p.rect) {
                    over.push(trf!("{} (右端 {:.0} > 枠 {:.0})", "{} (right edge {:.0} > frame {:.0})", p.name, p.rect.max.x, p.frame.max.x));
                }
            }
        }
    }
    rig.app.scroll_left_end = false;
    outside.dedup();
    over.dedup();
    check(tr("部品がウィンドウの中にある", "All widgets are inside the window"), outside.is_empty(), outside.join(" / ").chars().take(90).collect());
    check(tr("枠からはみ出た部品が無い", "No widget overflows its frame"), over.is_empty(), over.join(" / ").chars().take(90).collect());
    rig.app.tab = TopTab::Run;
    rig.frame();
    let bar = rig.app.placed.iter().find(|p| p.name == "配色ボタン").map(|p| p.rect);
    let win = Rect::from_min_size(Pos2::ZERO, rig.size);
    check(
        tr("下のバーがウィンドウの中にある", "The bottom bar is inside the window"),
        bar.is_some_and(|b| win.contains_rect(b)),
        bar.map(|b| trf!("ボタン下端 {:.0} / ウィンドウ {:.0}", "button bottom {:.0} / window {:.0}", b.max.y, win.max.y))
            .unwrap_or_else(|| tr("置かれていない", "not placed").into()),
    );

    // --- 明→暗→明 ---
    let r = super::worker::guarded(|| {
        let first = rig.app.s.theme;
        for name in [ThemeName::Dark, ThemeName::Light, first] {
            rig.app.set_theme(name);
            for tab in [TopTab::Run, TopTab::Env, TopTab::Help] {
                rig.app.tab = tab;
                rig.frame();
            }
        }
        rig.app.s.theme
    });
    match r {
        Ok(t) => check(tr("配色を切り替えられる", "The color theme can be switched"), true, trf!("最後は {}", "last: {}", t.key())),
        Err((m, _)) => check(tr("配色を切り替えられる", "The color theme can be switched"), false, m),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 天体名と機材の記憶(cache.json)を一時ファイルへ向ける(解析まで進むテストが、利用者の記憶を書き換えないように)
    fn temp_cache() {
        zahyou_net::cache::override_path(std::env::temp_dir().join(format!("zahyou-test-cache-{}.json", std::process::id())));
    }

    /// テストの画像: `$ZAHYOU_TEST_IMAGES/Downloads/<name>`(ZAHYOU_TEST_IMAGES が無ければホームフォルダー。
    /// 作者のホームの絶対パスをソースに書かない)。
    fn test_image(name: &str) -> std::path::PathBuf {
        std::env::var_os("ZAHYOU_TEST_IMAGES")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(std::path::PathBuf::from)
            .unwrap_or_default()
            .join("Downloads")
            .join(name)
    }

    #[test]
    fn 中止すると中止しましたと出る() {
        let img = test_image("Capture_00001 00_10_33.fits");
        if !img.exists() {
            eprintln!("SKIP: {} が無い", img.display());
            return;
        }
        temp_cache();
        super::super::settings::override_path(std::env::temp_dir().join("zahyou-test-cancel.json"));
        let ctx = egui::Context::default();
        let (defs, report) = fonts::build();
        ctx.set_fonts(defs);
        let opts = Options { headless: true, debug_wcs: None, no_startup_checks: true, no_save: true, ..Default::default() };
        let app = ZahyouApp::new(&ctx, report, opts);
        let mut rig = Rig { ctx, app, size: vec2(1180.0, 780.0) };
        rig.frame();
        rig.app.s.image = img.display().to_string();
        rig.app.s.solve = Solve::Offline;
        rig.app.start_analysis(None);
        assert!(rig.app.busy);
        rig.app.cancel();
        assert!(rig.app.log_run.contains("■ 中止します"));
        assert!(rig.pump(60.0, |a| !a.busy), "止まらない");
        rig.pump(0.2, |_| false);
        assert_eq!(rig.app.detail, "中止しました。");
        assert_eq!(rig.app.status, "中止しました。");
        // 二重には走らない
        rig.app.start_analysis(None);
        rig.app.start_analysis(None);
        assert!(rig.app.dialogs.iter().any(|d| d.contains("いま別の処理が動いています")));
        rig.pump(60.0, |a| !a.busy);
    }

    /// 画面から「中止」を押してから、解析のワーカーが止まる(busy が下りる)までの時間を測る。手で回す:
    ///   cargo test -p zahyou --release 中止の遅れ -- --ignored --nocapture
    /// 解けない画像(ピンぼけの実写。$ZAHYOU_TEST_IMAGES/Downloads/Capture_00001 00_55_14.fits)を目標なし・
    /// オフラインで解かせ、始めてから 0.5〜8 秒後に押す。画面は 30 ms ごとに回すので、その分の粒の粗さがある。
    /// 利用者の設定には書かない(gui.json は一時ファイル。目標なしなので cache.json も読み書きしない)。
    #[test]
    #[ignore]
    fn 中止の遅れを測る() {
        let img = test_image("Capture_00001 00_55_14.fits");
        if !img.exists() || !Path::new(crate::pipeline::DEFAULT_INDEX_DIR).is_dir() {
            eprintln!("SKIP: {} かインデックスファイルが無い", img.display());
            return;
        }
        temp_cache();
        super::super::settings::override_path(std::env::temp_dir().join("zahyou-test-cancel-lag.json"));
        let ctx = egui::Context::default();
        let (defs, report) = fonts::build();
        ctx.set_fonts(defs);
        let opts = Options { headless: true, debug_wcs: None, no_startup_checks: true, no_save: true, ..Default::default() };
        let app = ZahyouApp::new(&ctx, report, opts);
        let mut rig = Rig { ctx, app, size: vec2(1180.0, 780.0) };
        let mut worst: f64 = 0.0;
        for after in [0.5, 1.0, 2.0, 3.0, 5.0, 8.0] {
            rig.app.s.image = img.display().to_string();
            rig.app.s.mode = Mode::None;
            rig.app.s.solve = Solve::Offline;
            rig.frame();
            rig.app.start_analysis(None);
            assert!(rig.app.busy);
            let t0 = Instant::now();
            assert!(!rig.pump(after, |a| !a.busy), "{after} 秒より前に終わった(解けない画像のはず)");
            let t_cancel = Instant::now();
            rig.app.cancel();
            assert!(rig.pump(30.0, |a| !a.busy), "止まらない");
            let lag = t_cancel.elapsed().as_secs_f64();
            worst = worst.max(lag);
            rig.pump(0.1, |_| false);
            eprintln!(
                "始めて {:.2} 秒で中止 → {lag:.3} 秒で止まった / ステータスバー {:?}",
                (t_cancel - t0).as_secs_f64(),
                rig.app.status
            );
            assert_eq!(rig.app.status, "中止しました。");
        }
        eprintln!("画面からの中止: 最大の遅れ {worst:.3} 秒(画面を回す間隔 30 ms 込み)");
        assert!(worst < 1.0, "中止の遅れが 1 秒を超えた: {worst:.3} 秒");
    }

    #[test]
    fn 画像が無いと知らせる() {
        temp_cache();
        super::super::settings::override_path(std::env::temp_dir().join("zahyou-test-cancel.json"));
        let ctx = egui::Context::default();
        let opts = Options { headless: true, debug_wcs: None, no_startup_checks: true, no_save: true, ..Default::default() };
        let mut app = ZahyouApp::new(&ctx, Default::default(), opts);
        app.s.image = r"C:\no\such\file.fits".into();
        app.start_analysis(None);
        assert!(!app.busy);
        assert_eq!(app.dialogs.last().map(String::as_str), Some("画像を選んでください。"));
        app.s.image = std::env::current_exe().unwrap().display().to_string();
        app.s.mode = Mode::StarName;
        app.s.name = "  ".into();
        app.start_analysis(None);
        assert!(app.dialogs.last().unwrap().starts_with("目標の天体名を入れてください。"));
        // 準備タブ: スケールを選ばずに「選んだスケールをダウンロード」
        app.download_index(None);
        assert_eq!(app.dialogs.last().map(String::as_str), Some("ダウンロードするスケールにチェックを入れてください。"));
        // 焦点距離が空で「必要なスケールを選ぶ」
        app.recommend(None);
        assert!(app.dialogs.last().unwrap().starts_with("焦点距離とセンサー横幅 [mm] を入れてください。"));
        // 更新を確認する前に「更新する」
        app.apply_update(None);
        assert_eq!(app.dialogs.last().map(String::as_str), Some("先に「更新を確認」を押してください。"));
    }

    /// ウィンドウを出さない画面(確認はいつも「キャンセル」)。設定は一時ファイル、インデックスファイルの置き場所は空のフォルダー
    fn headless_app(sub: &str) -> (ZahyouApp, std::path::PathBuf) {
        temp_cache();
        super::super::settings::override_path(std::env::temp_dir().join("zahyou-test-cancel.json"));
        let ctx = egui::Context::default();
        let opts = Options { headless: true, debug_wcs: None, no_startup_checks: true, no_save: true, ..Default::default() };
        let mut app = ZahyouApp::new(&ctx, Default::default(), opts);
        let dir = std::env::temp_dir().join(format!("zahyou-gui-empty-{sub}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        app.s.indexdir = dir.display().to_string();
        (app, dir)
    }

    /// ワーカーの処理と、その続きの処理が終わるまで回す
    fn settle(app: &mut ZahyouApp) {
        let t0 = std::time::Instant::now();
        while app.busy || app.has_actions() {
            assert!(t0.elapsed().as_secs() < 30, "終わらない");
            app.pump();
            app.run_actions(None);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    #[test]
    fn 探索半径がおかしいと始めない() {
        let (mut app, dir) = headless_app("radius");
        app.s.image = std::env::current_exe().unwrap().display().to_string();
        app.s.mode = Mode::None;
        for r in ["-3", "0", "abc"] {
            app.s.radius = r.into();
            app.start_analysis(None);
            assert!(!app.busy, "{r} で始めた");
            assert_eq!(
                app.dialogs.last().map(String::as_str),
                Some(format!("探索半径の「{r}」は使えません。\n0 より大きい数 (度) を入れてください。空欄なら 5° で探します。").as_str())
            );
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    /// 「拡大」で四角のドラッグをくり返しても、範囲がつぶれず、描き終わること(下限が無かったころは、範囲の幅が 0 に近づいて
    /// 破線を作る処理が終わらなくなった)
    #[test]
    fn 四角の拡大をくり返しても止まらない() {
        use eframe::egui::{Event, Modifiers, PointerButton, pos2, vec2};
        let (mut app, dir) = headless_app("box-zoom");
        let ctx = egui::Context::default();
        let (defs, _) = super::super::fonts::build();
        ctx.set_fonts(defs);
        let sc = 1.0 / 3600.0;
        let wcs = zahyou_wcs::Wcs::tan(zahyou_wcs::radec_to_xyz(80.0, 20.0), [3000.0, 2000.0], [[-sc, 0.0], [0.0, sc]]);
        let img = zahyou_image::Image2D::new(6000, 4000, (0..24_000_000u32).map(|i| (i % 251) as f32).collect()).unwrap();
        let fig = zahyou_plot::figure_original(&img, &wcs, &[], Some((80.1, 20.1)), false, false).unwrap();
        app.figs[0] = Some(super::super::figure::FigureView::new(std::sync::Arc::new(super::super::bridge::figure_to_scene(&fig)), "t"));
        app.out_tab = super::super::settings::ResultTab::Orig;
        app.figs[0].as_mut().unwrap().tool = super::super::figure::Tool::Zoom;
        let size = egui::vec2(1180.0, 780.0);
        let run = |app: &mut ZahyouApp, events: Vec<Event>| {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)), events, ..Default::default() };
            let out = ctx.run(input, |c| app.frame_with(c, None));
            let shapes = out.shapes.len();
            assert!(shapes < 100_000, "描く物が {shapes} 個");
            let _ = ctx.tessellate(out.shapes, out.pixels_per_point);
        };
        run(&mut app, vec![]);
        run(&mut app, vec![]);
        let btn = |p, pressed| Event::PointerButton { pos: p, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        let w0 = app.figs[0].as_ref().unwrap().view;
        for k in 0..60 {
            let a = pos2(800.0 + (k % 7) as f32 * 9.0, 380.0 + (k % 5) as f32 * 11.0);
            let b = a + vec2(40.0, 32.0);
            run(&mut app, vec![Event::PointerMoved(a)]);
            run(&mut app, vec![btn(a, true)]);
            run(&mut app, vec![Event::PointerMoved(a + (b - a) * 0.3)]);
            run(&mut app, vec![Event::PointerMoved(b)]);
            run(&mut app, vec![btn(b, false)]);
            run(&mut app, vec![]);
        }
        let v = app.figs[0].as_ref().unwrap().view;
        let (w, h) = (v.x1 - v.x0, v.y1 - v.y0);
        assert!(w < (w0.x1 - w0.x0) / 100.0, "拡大できていない: {v:?}");
        assert!(w.min(h) > 1.9 && w.is_finite() && h.is_finite(), "{v:?}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// 描く途中で panic しても続けて使えること。続けば図を閉じ、それでも続けば知らせの画面にする
    #[test]
    fn 描画のエラーで終わらない() {
        let (mut app, dir) = headless_app("draw-panic");
        let ctx = egui::Context::default();
        let (defs, _) = super::super::fonts::build();
        ctx.set_fonts(defs);
        let run = |app: &mut ZahyouApp| {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 780.0))), ..Default::default() };
            let _ = ctx.run(input, |c| app.frame_with(c, None));
        };
        run(&mut app);
        // 1 回だけ: 次のフレームからはふつうに描く
        app.test_draw_panics = 1;
        run(&mut app);
        assert!(app.log_run.contains("試験のエラー"));
        run(&mut app);
        assert!(!app.placed.is_empty(), "次のフレームが描けていない");
        // ずっと続く: ログは埋めない。知らせの画面になり、そのあとも落ちない
        let n = app.log_run.lines().count();
        app.test_draw_panics = 1000;
        for _ in 0..30 {
            run(&mut app);
        }
        assert!(app.test_draw_panics >= 990, "知らせの画面に替わっていない");
        let more = app.log_run.lines().count() - n;
        assert!(more < 60, "ログが {more} 行増えた");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// GPU のメモリー不足などのとき、図を閉じてログに理由を出す(図を貼ったままだと、画面が描かれなくなる)
    #[test]
    fn 描画のメモリー不足で図を閉じる() {
        let (mut app, dir) = headless_app("gpu-error");
        let ctx = egui::Context::default();
        app.out_tab = super::super::settings::ResultTab::Orig;
        app.figs[0] = Some(super::super::figure::FigureView::new(std::sync::Arc::new(super::super::scene::Scene::empty()), "t"));
        app.on_gpu_errors(&ctx, Vec::new());
        assert!(app.figs[0].is_some());
        app.on_gpu_errors(&ctx, vec!["Out of Memory".into()]);
        assert!(app.figs.iter().all(Option::is_none));
        assert!(matches!(app.out_tab, super::super::settings::ResultTab::Log));
        assert!(app.log_run.contains("Out of Memory"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn まとめて準備は落とす前に必ず聞く() {
        let (mut app, dir) = headless_app("prepare");
        // (a) チェックがあっても聞く(確認は「キャンセル」なのでダウンロードしない)
        for s in [5202u32, 5203] {
            app.marks.insert(s, true);
        }
        let n = app.dialogs.len();
        app.prepare_all(None);
        settle(&mut app);
        assert!(!app.busy, "確認なしでダウンロードし始めた");
        assert_eq!(app.dialogs.len(), n + 1);
        assert!(app.dialogs.last().unwrap().starts_with("チェックを入れたスケールをそろえます。\n足りないスケール 2 個"), "{:?}", app.dialogs.last());
        // (b) 「おすすめをまとめてダウンロード」をキャンセルしたらチェックを元に戻す
        let before = app.marks.clone();
        app.download_recommended(None);
        settle(&mut app);
        assert!(!app.busy);
        assert!(app.dialogs.last().unwrap().starts_with("画角 "), "{:?}", app.dialogs.last());
        assert_eq!(app.marks, before, "キャンセルしたのにチェックが残った");
        for v in app.marks.values_mut() {
            *v = false;
        }
        // チェックが無ければおすすめのスケールについて聞く
        app.prepare_all(None);
        settle(&mut app);
        assert!(!app.busy);
        assert!(app.dialogs.last().unwrap().starts_with("スケールが選ばれていないので、おすすめ"), "{:?}", app.dialogs.last());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn 置き場所を変えたら前の結果で判断しない() {
        let (mut app, dir) = headless_app("stale");
        // 前の置き場所でおすすめのスケールが全部そろっていた、という古い結果
        let mut old = super::super::survey::Survey::default();
        old.index.dir = std::path::PathBuf::from(r"C:\somewhere\else");
        old.index.scales = zahyou_net::recommended_scales();
        old.ready = true;
        app.env_state = Some(old.clone());
        // 新しい(空の)置き場所で押す: 数え直すので「そろっています」とは言わず、容量を聞く
        app.download_recommended(None);
        settle(&mut app);
        assert!(!app.busy);
        assert_ne!(app.status, "おすすめのスケールはすべてそろっています。");
        assert!(app.dialogs.last().is_some_and(|d| d.starts_with("画角 ")), "{:?}", app.dialogs.last());
        for v in app.marks.values_mut() {
            *v = false;
        }
        let n = app.dialogs.len();
        app.prepare_all(None);
        settle(&mut app);
        assert!(!app.busy, "確認なしでダウンロードし始めた");
        assert_eq!(app.dialogs.len(), n + 1);
        // 置き場所を変えたら表は「未確認」に戻り、前の置き場所の結果が(調べ終わって)届いても使わない
        app.forget_env();
        assert!(app.env_state.is_none());
        assert!(app.env_rows.iter().all(|r| r.0.is_none()));
        app.job(super::super::worker::LogTo::Env).send(super::super::worker::Msg::Env(Box::new(old)));
        app.pump();
        assert!(app.env_state.is_none(), "前の置き場所の結果を使った");
        // 今の置き場所の結果は使う
        let now = super::super::survey::survey(&app.index_dir());
        app.job(super::super::worker::LogTo::Env).send(super::super::worker::Msg::Env(Box::new(now)));
        app.pump();
        assert!(app.env_state.is_some());
        let _ = std::fs::remove_dir_all(dir);
    }
}
