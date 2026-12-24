//! 画面の本体(Python 版の class App)。状態・ワーカーとの受け渡し・ボタンの処理。
//! 各タブの部品の並べ方は run_tab.rs / env_tab.rs / help_tab.rs。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use eframe::egui;

use super::bridge::{self, FigureOut, ResultView};
use super::figure::{FigAction, FigureView};
use super::fonts::FontReport;
use super::settings::{Mode, ResultTab, Settings};
use super::survey::{self, Survey};
use super::theme::{self, Theme};
use super::widgets::Placed;
use super::worker::{self, Job, LogTo, Msg};
use crate::APP_VER;
use zahyou_i18n::{tr, trf};

pub const APP_NAME: &str = "zahyou";

/// 起動したときのログの 1 行目(例「zahyou v7.0.0-beta.N (β版・Rust 版)   フォント: …」。正式版なら「(Rust 版)」)。
/// ウィンドウを開いていれば、次の行に描き方と GPU(`RENDER_INFO`)を書く。
/// 解析ログの見出し(pipeline の「  zahyou バージョン   画像名」)は Python の基準値と比べる行なので、そちらには添えない
pub fn startup_line(fonts: &str) -> String {
    let kind = match zahyou_net::update::prerelease_label(APP_VER) {
        Some(l) => trf!("{l}・Rust 版", "{l}, Rust edition"),
        None => tr("Rust 版", "Rust edition").to_string(),
    };
    trf!("{APP_NAME} {APP_VER} ({kind})   フォント: {fonts}", "{APP_NAME} {APP_VER} ({kind})   Fonts: {fonts}")
}

/// 上のタブ
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TopTab {
    Run,
    Env,
    Help,
}

/// 進み具合のバーの状態
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Progress {
    Idle,
    /// 処理中(どこまで進んだか分からない)。始めた時刻(egui の秒)
    Busy(f64),
    /// ダウンロードなど (済み, 全体)
    Det(u64, u64),
}

/// ダイアログの持ち主(本体のウィンドウ)。None なら持ち主なし(自己診断・画面を出さないとき)
pub type Host<'a> = Option<&'a eframe::Frame>;

/// 画面の部品から頼まれた処理(ダイアログを出しうるもの)。描き終えてから、本体のウィンドウを持ち主にして順に行う
/// (eframe の Frame は update の間しか借りられないので、描く途中の部品からは直接呼ばない)
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    ChooseImage,
    StartAnalysis,
    SaveFigure(usize),
    ChooseIndexDir,
    Survey,
    Recommend,
    DownloadRecommended,
    DownloadIndex,
    DownloadGaiaTable,
    PrepareAll,
    CheckUpdate,
    ApplyUpdate,
    /// 「おすすめをまとめてダウンロード」の続き(今あるスケールを数え終わった)
    RecommendedCounted(Vec<u32>),
    /// 「まとめて準備する」の続き(今あるスケールを数え終わった)
    PrepareCounted(Vec<u32>),
}

/// 起動のしかた(画面の撮影・自己診断のときの指定)
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// OS のダイアログを出さない(自己診断)。確認は「いいえ」、知らせはログへ
    pub headless: bool,
    /// 解析の結果を解かずに、この WCS で出す(隠しの引数 --debug-wcs)
    pub debug_wcs: Option<PathBuf>,
    /// 起動したついでの確認(インデックスファイル・更新)をしない
    pub no_startup_checks: bool,
    /// 設定を保存しない(画面の撮影)
    pub no_save: bool,
    /// ダイアログの答え(headless のときだけ。画面を自動で操作する --exercise が使う)
    pub fake: Option<Fake>,
    /// この枚数を描いたら GPU のデバイスを捨てる(開き直しのテスト。隠しの引数 --debug-lose-gpu)
    pub debug_lose_gpu: Option<u64>,
}

/// OS のダイアログの代わりの答え
#[derive(Clone, Debug, Default)]
pub struct Fake {
    /// 確認に「OK」と答える
    pub yes: bool,
    /// ファイル・フォルダーの選択の答え
    pub path: Option<PathBuf>,
}

/// 結果の 3 つの数字の見出しの既定
pub fn caps_target() -> [&'static str; 3] {
    [
        tr("画像中心から目標までの距離", "Distance from image center to target"),
        tr("赤経 (RA) 方向", "RA direction"),
        tr("赤緯 (Dec) 方向", "Dec direction"),
    ]
}
pub fn detail_start() -> &'static str {
    tr("画像を選んで「解析を実行」を押してください。", "Select an image and press \"Run analysis\".")
}
/// 「オンラインのみ」で API キーの欄が空のときの知らせ(始めない)。日本語の原文。画面に出すのは `online_needs_key()`
pub const ONLINE_NEEDS_KEY: &str = "API キーが空です。\n「オンラインのみ」には nova.astrometry.net の API キーが要ります。\n[解析] の「API キー」の欄に入れるか (「元に戻す」で既定のキーに戻ります)、\n「方法」を「自動」か「オフラインのみ」にしてください。";
pub fn online_needs_key() -> &'static str {
    tr(
        ONLINE_NEEDS_KEY,
        "The API key is empty.\n\"Online only\" requires a nova.astrometry.net API key.\nEnter one in the \"API key\" field on the [Analyze] tab (\"Reset\" restores the default key),\nor set \"Method\" to \"Auto\" or \"Offline only\".",
    )
}

pub struct ZahyouApp {
    pub s: Settings,
    pub th: &'static Theme,
    pub opts: Options,
    pub tab: TopTab,
    /// 結果の内側のタブ(今見ているもの)
    pub out_tab: ResultTab,

    // --- 結果 ---
    pub caps: [String; 3],
    pub vals: [String; 3],
    pub detail: String,
    pub figs: [Option<FigureView>; 2],
    pub fig_src: [Option<FigureOut>; 2],
    // 前回の結果(ResultView)は持ち続けない。以前は last_result に入れていたが読む所が無く、図(縮小の段階と rgba。
    // 24 MP・目標ありで約 450 MB)を、clear_figures() のあとも次の結果が来るまで握っていた。
    // 表示と保存に要る分は figs・fig_src が Arc で持つ。「前の結果」を使う機能を足すなら、そのとき足し直す。

    // --- ログ・状態 ---
    pub log_run: String,
    pub log_env: String,
    pub status: String,
    pub progress: Progress,
    pub busy: bool,
    pub cancel: Arc<AtomicBool>,
    log_target: LogTo,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    pub ctx: egui::Context,

    // --- 準備 ---
    pub env_state: Option<Survey>,
    /// 表の 3 行(インデックスファイル・検査・総合): (OK か, 文)。None は未確認
    pub env_rows: [(Option<bool>, String); 3],
    /// 表のもう 1 行(クロスマッチ表。無くても解析できるので「総合」には入れない)
    pub gaia_row: (Option<bool>, String),
    pub lbl_env: String,
    pub marks: BTreeMap<u32, bool>,

    // --- 解析の枠 ---
    /// API キーの欄を伏せ字にせず見せる(覚えない。起動するたびに伏せ字)
    pub show_api_key: bool,
    /// 自己診断: ［解析］タブの左の列をいちばん下まで送って描く(小さいウィンドウで下に隠れる欄も、送ればウィンドウに入るかを見る)
    pub scroll_left_end: bool,
    /// ［解析］タブの左の列を送れる量 [pt](描くたびに測る。scroll_left_end のときに使う)
    pub left_scroll_max: f32,

    // --- 更新 ---
    pub update_msg: String,
    pub update_state: Option<zahyou_net::UpdateCheck>,
    pub update_can_apply: bool,

    // --- そのほか ---
    pub fonts: FontReport,
    pub frames: u64,
    pub first_frame_ms: Option<f64>,
    /// 自己診断の記録: 出したダイアログの文
    pub dialogs: Vec<String>,
    /// 自己診断の記録: 部品の矩形
    pub placed: Vec<Placed>,
    pub window_rect: egui::Rect,
    quit_at: Option<Instant>,
    /// 画面の自分の撮影(--shot)
    pub shot: Option<super::shot::ShotPlan>,
    /// 頼まれた処理(このフレームを描き終えてから行う)
    actions: Vec<Action>,
    /// 今の重い処理が終わったら行う処理(ワーカーから Msg::Next で届く)
    next_action: Option<Action>,

    // --- エラーの受け止め(frame_with) ---
    /// 続けて描けなかった枚数
    draw_failures: u32,
    /// 最後のエラーの文(描画を止めたときの画面に出す)と、同じエラーが続いた数
    ui_error: (String, u32),
    /// GPU が失われたので閉じるところ
    closing_for_gpu: bool,
    /// 最後に settings::remember に渡した値
    remembered: Option<Settings>,
    /// 描画をこの回数だけ panic させる(テスト)
    #[cfg(test)]
    pub test_draw_panics: u32,
}

/// 解析の間、結果の欄に出す文
fn analyzing() -> &'static str {
    tr("解析しています...", "Analyzing...")
}

/// 続けてこれだけ描けなかったら、図を片付けてみる
const DRAW_FAILURES_DROP_FIGURES: u32 = 2;
/// 続けてこれだけ描けなかったら、描画を止めて知らせだけを出す
const DRAW_FAILURES_STOP: u32 = 4;
/// 画面のスレッドでファイルの有無や大きさを待つ時間の上限
const FILE_WAIT: Duration = Duration::from_millis(1500);
/// 同じ画面のエラーをログに書く数の上限
const UI_ERROR_LOG_MAX: u32 = 3;

impl ZahyouApp {
    pub fn new(ctx: &egui::Context, fonts: FontReport, opts: Options) -> ZahyouApp {
        let mut s = Settings::load();
        if zahyou_i18n::is_forced() {
            s.lang = zahyou_i18n::lang();
        } else {
            zahyou_i18n::set_lang(s.lang);
        }
        let th = theme::theme(s.theme);
        let (tx, rx) = channel();
        let mut marks = BTreeMap::new();
        for (sc, _, _) in zahyou_net::SCALE_FOV {
            marks.insert(*sc, false);
        }
        let mut app = ZahyouApp {
            out_tab: ResultTab::Orig,
            s,
            th,
            opts,
            tab: TopTab::Run,
            caps: caps_target().map(String::from),
            vals: ["—", "—", "—"].map(String::from),
            detail: detail_start().into(),
            figs: [None, None],
            fig_src: [None, None],
            log_run: String::new(),
            log_env: String::new(),
            status: String::new(),
            progress: Progress::Idle,
            busy: false,
            cancel: Arc::new(AtomicBool::new(false)),
            log_target: LogTo::Run,
            tx,
            rx,
            ctx: ctx.clone(),
            env_state: None,
            env_rows: [(None, tr("未確認", "Not checked").into()), (None, tr("未確認", "Not checked").into()), (None, tr("未確認", "Not checked").into())],
            gaia_row: (None, tr("未確認", "Not checked").into()),
            lbl_env: String::new(),
            marks,
            show_api_key: false,
            scroll_left_end: false,
            left_scroll_max: 0.0,
            update_msg: String::new(),
            update_state: None,
            update_can_apply: false,
            fonts,
            frames: 0,
            first_frame_ms: None,
            dialogs: Vec::new(),
            placed: Vec::new(),
            window_rect: egui::Rect::NOTHING,
            quit_at: None,
            shot: None,
            actions: Vec::new(),
            next_action: None,
            draw_failures: 0,
            ui_error: (String::new(), 0),
            closing_for_gpu: false,
            remembered: None,
            #[cfg(test)]
            test_draw_panics: 0,
        };
        theme::apply(ctx, app.th);
        app.startup();
        app
    }

    // ============================================================ 起動時 ===
    fn startup(&mut self) {
        self.log_run_line(&startup_line(&self.fonts.summary()));
        // 開いた描き方と GPU(問い合わせのときに分かるように。ウィンドウを出さない自己診断・テストでは空)
        if let Some(r) = crate::RENDER_INFO.get() {
            self.log_run_line(&trf!("描画: {r}", "Rendering: {r}"));
        }
        if std::env::var_os(crate::GPU_LOST_ENV).is_some() {
            self.log_run_line(tr(
                "⚠️ GPU がリセットされたか、描画でエラーが起きたため、画面を開き直しました。入力欄の値は残っていますが、解析の結果は消えています。",
                "⚠️ The window was reopened because the GPU was reset or a rendering error occurred. The values you entered are kept, but the analysis result is gone.",
            ));
            if let Some(l) = super::errors::where_logged() {
                self.log_run_line(&l);
            }
        }
        if self.opts.no_startup_checks {
            return;
        }
        // 前のバージョンの入れ替えで残った zahyou.exe.old を消す(入れ替えの直後は古いプロセスが終わるのを少し待つ)
        if let Ok(exe) = std::env::current_exe() {
            worker::spawn_quiet(self.job(LogTo::Run), "cleanup-old", move |_| {
                let _ = zahyou_net::cleanup_old_versions(&exe, Duration::from_secs(10));
            });
        }
        // インデックスファイル(画面はふさがない)
        let dir = self.index_dir();
        let job = self.job(LogTo::Env);
        worker::spawn_quiet(job, "survey-quiet", move |job| {
            let st = survey::survey(&dir);
            let idx = &st.index;
            if st.ready {
                let fov = idx.fov.map(|(a, b)| trf!(" / 画角 {}′〜{}′", " / FOV {}′–{}′", survey::g(a), survey::g(b))).unwrap_or_default();
                job.log(&trf!(
                    "✅ オフライン解析できます (インデックスファイル {} 個{fov})",
                    "✅ Offline analysis is available ({} index files{fov})",
                    idx.files
                ));
            } else {
                job.log(tr("❌ オフライン解析はまだ使えません。", "❌ Offline analysis is not available yet."));
            }
            for m in &st.notes {
                job.log(&format!("  ⚠️ {m}"));
            }
            if !st.ready {
                job.log(tr(
                    "「まとめて準備する」を押すと、インデックスファイルをダウンロードします。",
                    "Press \"Set up everything\" to download the index files.",
                ));
            }
            job.send(Msg::Env(Box::new(st)));
        });
        // 更新(起動時に確認する設定のときだけ。試作版は問い合わせない)
        if self.s.update_auto {
            let job = self.job(LogTo::Run);
            worker::spawn_quiet(job, "update-quiet", move |job| {
                let exe = std::env::current_exe().unwrap_or_default();
                let never = || false;
                let chk = zahyou_net::check_update(&exe, APP_VER, &never);
                job.send(Msg::Update(Box::new(chk), true));
            });
        }
    }

    // ============================================================ 仕組み ===
    pub fn job(&self, to: LogTo) -> Job {
        Job::new(self.tx.clone(), self.cancel.clone(), to, self.ctx.clone())
    }

    pub fn index_dir(&self) -> PathBuf {
        let d = self.s.indexdir.trim();
        PathBuf::from(if d.is_empty() { super::settings::DEFAULT_INDEX_DIR } else { d })
    }

    /// 重い処理を 1 本だけ走らせる(Python の _bg)。動いていれば断る。
    pub fn bg(&mut self, host: Host, label: &str, to: LogTo, f: impl FnOnce(&Job) -> String + Send + 'static) -> bool {
        if self.busy {
            self.info(host, tr("いま別の処理が動いています。", "Another task is already running."));
            return false;
        }
        self.busy = true;
        self.cancel.store(false, Ordering::Relaxed);
        self.log_target = to;
        self.status = label.to_string();
        self.progress = Progress::Busy(self.ctx.input(|i| i.time));
        worker::spawn_busy(self.job(to), "zahyou-worker", f);
        true
    }

    /// ワーカーからの用事を片付ける(毎フレーム)
    pub fn pump(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Log(LogTo::Run, s) => self.log_run_line(&s),
                Msg::Log(LogTo::Env, s) => self.log_env_line(&s),
                Msg::Progress(d, t) => {
                    self.progress = Progress::Det(d, t);
                    let pct = if t > 0 { 100.0 * d as f64 / t as f64 } else { 0.0 };
                    self.status = format!(
                        "{} / {}  ({pct:.0}%)",
                        zahyou_net::human(d as f64),
                        zahyou_net::human(t as f64)
                    );
                }
                Msg::Run(r) => self.show_result(*r),
                Msg::Env(st) => self.show_env(*st),
                Msg::Update(chk, quiet) => self.show_update(*chk, quiet),
                Msg::Marks(need) => {
                    for (k, v) in self.marks.iter_mut() {
                        *v = need.contains(k);
                    }
                }
                Msg::QuitForUpdate => {
                    self.save_settings();
                    self.quit_at = Some(Instant::now() + Duration::from_millis(400));
                }
                Msg::Saved(r) => {
                    self.status = match r {
                        Ok(p) => trf!("図を保存しました: {p}", "Figure saved: {p}"),
                        Err(e) => trf!("図を保存できませんでした: {e}", "Could not save the figure: {e}"),
                    };
                }
                Msg::Next(a) => self.next_action = Some(a),
                Msg::Done(final_msg) => {
                    self.busy = false;
                    self.status = final_msg;
                    self.progress = Progress::Idle;
                    // 続きの処理は busy を下ろしてから(続きも重い処理を始めるため)
                    self.actions.extend(self.next_action.take());
                }
                Msg::Failed { to, msg, detail } => {
                    let mut lines = vec![String::new(), format!("❌ panic: {msg}")];
                    lines.extend(detail.iter().rev().take(12).rev().map(|l| format!("   {l}")));
                    lines.extend(super::errors::where_logged());
                    for l in lines {
                        match to {
                            LogTo::Run => self.log_run_line(&l),
                            LogTo::Env => self.log_env_line(&l),
                        }
                    }
                    self.status = tr("失敗しました。ログを見てください。", "Failed. See the log.").into();
                    if to == LogTo::Run && self.detail == analyzing() {
                        self.detail = tr("解析の途中でエラーが起きました。", "An error occurred during the analysis.").into();
                    }
                }
            }
        }
        if let Some(t) = self.quit_at
            && Instant::now() >= t
        {
            self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            self.quit_at = None;
        }
    }

    pub fn log_run_line(&mut self, s: &str) {
        push_log_text(&mut self.log_run, s);
    }
    pub fn log_env_line(&mut self, s: &str) {
        push_log_text(&mut self.log_env, s);
    }
    fn log_to(&mut self, to: LogTo, s: &str) {
        match to {
            LogTo::Run => self.log_run_line(s),
            LogTo::Env => self.log_env_line(s),
        }
    }

    // ------------------------------------------------------------ ダイアログ ---
    /// 画面の部品から処理を頼む(描き終えてから行う)
    pub fn request(&mut self, a: Action) {
        self.actions.push(a);
    }

    /// 頼まれた処理を行う(ダイアログは host を持ち主にする = 出ている間は本体のウィンドウを操作できないモーダル)
    pub fn perform(&mut self, a: Action, host: Host) {
        match a {
            Action::ChooseImage => self.choose_image(host),
            Action::StartAnalysis => self.start_analysis(host),
            Action::SaveFigure(i) => self.save_figure(i, host),
            Action::ChooseIndexDir => self.choose_indexdir(host),
            Action::Survey => self.survey(host),
            Action::Recommend => self.recommend(host),
            Action::DownloadRecommended => self.download_recommended(host),
            Action::DownloadIndex => self.download_index(host),
            Action::DownloadGaiaTable => self.download_gaia_table(host),
            Action::PrepareAll => self.prepare_all(host),
            Action::CheckUpdate => self.check_update(host),
            Action::ApplyUpdate => self.apply_update(host),
            Action::RecommendedCounted(have) => self.recommended_counted(host, &have),
            Action::PrepareCounted(have) => self.prepare_counted(host, &have),
        }
    }

    /// 知らせ・確認のメッセージボックス(Python の messagebox)。持ち主があれば、そのウィンドウに従うモーダルにする
    fn message(
        &mut self,
        host: Host,
        text: &str,
        level: rfd::MessageLevel,
        buttons: rfd::MessageButtons,
    ) -> rfd::MessageDialogResult {
        self.dialogs.push(text.to_string());
        if self.opts.headless {
            let yes = self.opts.fake.as_ref().is_some_and(|f| f.yes);
            return if yes { rfd::MessageDialogResult::Ok } else { rfd::MessageDialogResult::Cancel };
        }
        let mut d = rfd::MessageDialog::new().set_title(APP_NAME).set_description(text).set_level(level).set_buttons(buttons);
        if let Some(f) = host {
            d = d.set_parent(f);
        }
        d.show()
    }

    /// ファイルの選択のダイアログ(持ち主があれば、そのウィンドウに従うモーダル)。`show` で開いて、選んだものを返す。
    /// headless ならダイアログを出さず、`Options::fake` の答えを返す
    fn file_dialog(&self, host: Host, show: impl FnOnce(rfd::FileDialog) -> Option<PathBuf>) -> Option<PathBuf> {
        if self.opts.headless {
            return self.opts.fake.as_ref().and_then(|f| f.path.clone());
        }
        let d = rfd::FileDialog::new();
        show(match host {
            Some(f) => d.set_parent(f),
            None => d,
        })
    }

    pub fn info(&mut self, host: Host, text: &str) {
        self.message(host, text, rfd::MessageLevel::Info, rfd::MessageButtons::Ok);
    }
    pub fn warn(&mut self, host: Host, text: &str) {
        self.message(host, text, rfd::MessageLevel::Warning, rfd::MessageButtons::Ok);
    }
    /// 確認(OK / キャンセル)。自己診断では「キャンセル」
    pub fn ask(&mut self, host: Host, text: &str) -> bool {
        matches!(
            self.message(host, text, rfd::MessageLevel::Info, rfd::MessageButtons::OkCancel),
            rfd::MessageDialogResult::Ok | rfd::MessageDialogResult::Yes
        )
    }

    // ============================================================ 設定 ===
    pub fn save_settings(&self) {
        if !self.opts.no_save {
            self.s.save();
        }
    }

    pub fn toggle_theme(&mut self) {
        self.s.theme = self.s.theme.toggled();
        self.th = theme::theme(self.s.theme);
        theme::apply(&self.ctx, self.th);
        self.save_settings();
    }

    /// 画面とログの言語を切り替える(次の描画から全部の文字が変わる。出したログはそのまま)
    pub fn set_lang(&mut self, l: zahyou_i18n::Lang) {
        self.s.lang = l;
        zahyou_i18n::set_lang(l);
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Title(crate::window_title()));
        self.save_settings();
    }

    pub fn set_theme(&mut self, name: super::theme::ThemeName) {
        self.s.theme = name;
        self.th = theme::theme(name);
        theme::apply(&self.ctx, self.th);
    }

    // ============================================================ 解析 ===
    pub fn choose_image(&mut self, host: Host) {
        let picked = self.file_dialog(host, |d| {
            d.set_title(tr("天体画像を選ぶ", "Select an astronomical image"))
                .add_filter(tr("天体画像", "Astronomical images"), &["fits", "fit", "fts", "fz", "png", "jpg", "jpeg", "tif", "tiff"])
                .add_filter("FITS", &["fits", "fit", "fts", "fz"])
                .add_filter(tr("画像", "Images"), &["png", "jpg", "jpeg", "tif", "tiff"])
                .add_filter(tr("すべて", "All files"), &["*"])
                .pick_file()
        });
        if let Some(p) = picked {
            self.s.image = p.display().to_string();
            if let Some(Ok(m)) = worker::with_limit(FILE_WAIT, { let p = p.clone(); move || std::fs::metadata(p) }) {
                let name = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                self.log_run_line(&trf!(
                    "画像を選びました: {name}  ({:.1} MB)",
                    "Image selected: {name}  ({:.1} MB)",
                    m.len() as f64 / 1024.0 / 1024.0
                ));
            }
        }
    }

    /// ウィンドウへドロップされたファイル(画像を選んだのと同じに扱う。v6 には無かった)
    fn take_dropped(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        if let Some(p) = dropped.into_iter().next() {
            self.s.image = p.display().to_string();
            self.tab = TopTab::Run;
            if let Some(Ok(m)) = worker::with_limit(FILE_WAIT, { let p = p.clone(); move || std::fs::metadata(p) }) {
                let name = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                self.log_run_line(&trf!(
                    "画像を選びました: {name}  ({:.1} MB)",
                    "Image selected: {name}  ({:.1} MB)",
                    m.len() as f64 / 1024.0 / 1024.0
                ));
            }
        }
    }

    /// 「解析を実行」
    pub fn start_analysis(&mut self, host: Host) {
        let path = self.s.image.trim().to_string();
        // 切れたネットワークのパスでは exists() が何十秒も返らないので、待つのは少しだけ(分からなければ解析のほうで確かめる)
        if path.is_empty() || worker::with_limit(FILE_WAIT, { let p = PathBuf::from(&path); move || p.exists() }) == Some(false) {
            self.warn(host, tr("画像を選んでください。", "Please select an image."));
            return;
        }
        if self.s.mode == Mode::StarName && self.s.name.trim().is_empty() {
            self.warn(
                host,
                tr(
                    "目標の天体名を入れてください。\n目標を決めずに画像の向きだけ知りたいときは「指定しない (完全ブラインド)」を選んでください。",
                    "Please enter the target's star name.\nIf you only want the image orientation without choosing a target, select \"None (fully blind)\".",
                ),
            );
            return;
        }
        // 探索半径が負・0・数でないと、ヒントの段階が黙って捨てられて全天を探すことになる(Python も始める前に止める)
        if let Some(m) = bridge::radius_problem(&self.s.radius) {
            self.warn(host, &m);
            return;
        }
        // 「オンラインのみ」は API キーの欄が空だと必ず解けない(「自動」は問い合わせを飛ばしてオフラインで解く)
        if let Some(m) = bridge::api_key_problem(&self.s) {
            self.warn(host, m);
            return;
        }
        if self.busy {
            self.info(host, tr("いま別の処理が動いています。", "Another task is already running."));
            return;
        }
        self.log_run.clear();
        self.clear_figures();
        // v6 は見出しを戻していなかった(ブラインドのあとに目標ありで解くと見出しが違ったまま)
        self.caps = caps_target().map(String::from);
        self.vals = ["—", "—", "—"].map(String::from);
        self.detail = analyzing().into();
        self.out_tab = ResultTab::Log; // こちらからの切り替え(好みとしては覚えない)
        let params = bridge::params(&self.s);
        let debug_wcs = self.opts.debug_wcs.clone();
        self.save_settings();
        let cancel = self.cancel.clone();
        self.bg(host, tr("解析しています...", "Analyzing..."), LogTo::Run, move |job| {
            let log = |l: &str| job.log(l);
            let r = bridge::run(&params, debug_wcs.as_deref(), &cancel, &log);
            let msg = if job.cancelled() { tr("中止しました。", "Stopped.").to_string() } else { r.status.clone() };
            job.send(Msg::Run(Box::new(r)));
            msg
        });
    }

    pub fn clear_figures(&mut self) {
        self.figs = [None, None];
        self.fig_src = [None, None];
    }

    pub(super) fn show_result(&mut self, r: ResultView) {
        if r.cancelled || self.cancel.load(Ordering::Relaxed) {
            self.detail = tr("中止しました。", "Stopped.").into();
            return;
        }
        if !r.solved {
            self.detail = tr("解けませんでした。ログを見てください。", "Not solved. See the Log tab.").into();
            return;
        }
        match &r.numbers {
            Some(n) => {
                self.caps = [n[0].0.clone(), n[1].0.clone(), n[2].0.clone()];
                self.vals = [n[0].1.clone(), n[1].1.clone(), n[2].1.clone()];
            }
            None => self.vals = ["—", "—", "—"].map(String::from),
        }
        if let Some(d) = &r.detail {
            self.detail = d.clone();
        }
        for (i, f) in r.figures.iter().take(2).enumerate() {
            self.figs[i] = Some(FigureView::new(f.scene.clone(), if i == 0 { "orig" } else { "northup" }));
            self.fig_src[i] = Some(f.clone());
        }
        // 前に見ていた表示に戻す。初めては「撮影時の向き」
        let mut want = self.s.result_tab;
        let has = |t: ResultTab, figs: &[Option<FigureView>; 2]| match t {
            ResultTab::Orig => figs[0].is_some(),
            ResultTab::NorthUp => figs[1].is_some(),
            ResultTab::Log => true,
        };
        if !has(want, &self.figs) {
            // 目標を指定していないときは「北が上」の図が無い
            want = if self.figs[0].is_some() { ResultTab::Orig } else { ResultTab::Log };
        }
        self.out_tab = want;
        // r はここで捨てる(図は figs・fig_src の Arc だけが持つ)
    }

    /// 結果の内側のタブを利用者が切り替えた(次からの既定にする)
    pub fn user_select_out(&mut self, t: ResultTab) {
        self.out_tab = t;
        if self.s.result_tab != t {
            self.s.result_tab = t;
            self.save_settings();
        }
    }

    /// 「中止」
    pub fn cancel(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.status = tr("中止しています...", "Stopping...").into();
        let to = self.log_target;
        self.log_to(to, "");
        self.log_to(to, tr("■ 中止します (数秒で止まります)...", "■ Stopping (this takes a few seconds)..."));
    }

    /// 図を保存する(「画像を保存」)
    pub fn save_figure(&mut self, which: usize, host: Host) {
        let Some(src) = self.fig_src.get(which).cloned().flatten() else {
            return;
        };
        // v6 と同じく、拡大・移動しているならその範囲のまま保存する(ダイアログを開く前の表示で決める)
        let view = self.figs.get(which).and_then(|f| f.as_ref()).and_then(|f| f.zoomed_view());
        let picked = self.file_dialog(host, |d| {
            d.set_title(tr("図を保存", "Save figure"))
                .set_file_name("image.png")
                .add_filter(tr("PNG 画像", "PNG image"), &["png"])
                .save_file()
        });
        let Some(path) = picked else {
            return;
        };
        let dark = self.s.theme == super::theme::ThemeName::Dark;
        let job = self.job(LogTo::Run);
        self.status = tr("図を保存しています...", "Saving the figure...").into();
        worker::spawn_quiet(job, "save-figure", move |job| {
            let r = bridge::save_figure(&src.source, &path, dark, view).map(|_| path.display().to_string());
            job.send(Msg::Saved(r));
        });
    }

    pub fn handle_fig_action(&mut self, which: usize, a: Option<FigAction>) {
        if let Some(FigAction::Save) = a {
            self.request(Action::SaveFigure(which));
        }
    }

    // ============================================================ 準備 ===
    pub fn choose_indexdir(&mut self, host: Host) {
        let picked = self.file_dialog(host, |d| d.set_title(tr("インデックスファイルの置き場所", "Index file folder")).pick_folder());
        if let Some(d) = picked {
            let d = d.display().to_string();
            self.s.indexdir = d.clone();
            self.forget_env();
            self.log_env_line(&trf!("インデックスファイルの置き場所: {d}", "Index file folder: {d}"));
            self.log_env_line(tr(
                "  「状態を確認」を押すと、この場所で調べ直します。",
                "  Press \"Check status\" to check this folder again.",
            ));
        }
    }

    /// 置き場所が変わったとき、前の置き場所で調べた結果を捨てて表を「未確認」に戻す
    /// (古い結果で「足りないスケールなし」などと判断しないように)。
    pub fn forget_env(&mut self) {
        self.env_state = None;
        self.env_rows = [(None, tr("未確認", "Not checked").into()), (None, tr("未確認", "Not checked").into()), (None, tr("未確認", "Not checked").into())];
        self.gaia_row = (None, tr("未確認", "Not checked").into());
        self.lbl_env.clear();
    }

    /// 「状態を確認」
    pub fn survey(&mut self, host: Host) {
        let dir = self.index_dir();
        self.bg(host, tr("インデックスファイルを調べています...", "Checking the index files..."), LogTo::Env, move |job| {
            let log = |l: &str| job.log(l);
            log(&"=".repeat(56));
            log(tr(
                "状態を確認しています (インデックスファイルを 1 本ずつ検査します)...",
                "Checking status (verifying the index files one by one)...",
            ));
            let st = survey::survey(&dir);
            survey::report(&st, &log);
            let msg = if st.ready {
                log(tr("✅ オフライン解析できます。", "✅ Offline analysis is available."));
                tr("オフライン解析できます。", "Offline analysis is available.")
            } else {
                log(tr(
                    "❌ まだ足りません。「まとめて準備する」を押してください。",
                    "❌ Not ready yet. Press \"Set up everything\".",
                ));
                tr("まだ準備が要ります。", "Setup is still needed.")
            };
            job.send(Msg::Env(Box::new(st)));
            msg.to_string()
        });
    }

    fn show_env(&mut self, st: Survey) {
        // 調べている間に置き場所を変えていたら、前の置き場所の結果なので使わない
        if st.index.dir != self.index_dir() {
            return;
        }
        let idx = &st.index;
        let chk = &st.check;
        self.env_rows[0] = if !idx.ok {
            (Some(false), trf!("{} にありません", "Not found in {}", idx.dir.display()))
        } else {
            let mut text = trf!("{} ファイル / {}", "{} files / {}", idx.files, zahyou_net::human(idx.bytes as f64));
            if !idx.partial.is_empty() {
                let p: Vec<String> = idx.partial.keys().map(|s| s.to_string()).collect();
                text += &trf!("  (未完了 {})", "  (incomplete: {})", p.join(", "));
            }
            (Some(idx.partial.is_empty()), text)
        };
        self.env_rows[1] = if chk.checked == 0 {
            (Some(false), tr("調べるものがありません", "Nothing to check").into())
        } else if !chk.bad.is_empty() {
            (Some(false), trf!("{} / {} ファイルに問題", "{} of {} files have problems", chk.bad.len(), chk.checked))
        } else {
            (Some(true), trf!("{} ファイルとも正常", "All {} files are OK", chk.checked))
        };
        self.env_rows[2] = (
            Some(st.ready),
            if st.ready { tr("オフライン解析できます", "Offline analysis is available") } else { tr("まだ足りません", "Not ready yet") }.into(),
        );
        self.gaia_row = survey::gaia_row(&st.gaia);
        let mut msg = trf!(
            "オフライン解析: {}",
            "Offline analysis: {}",
            if st.ready { tr("使えます", "available") } else { tr("まだ準備が要ります", "setup still needed") }
        );
        if let Some((a, b)) = idx.fov {
            msg += &trf!(" / 解ける画角 {}′〜{}′", " / solvable FOV {}′–{}′", survey::g(a), survey::g(b));
        }
        self.lbl_env = msg;
        // 既にあるスケールは外しておく
        for (s, v) in self.marks.iter_mut() {
            if idx.scales.contains(s) {
                *v = false;
            }
        }
        self.env_state = Some(st);
    }

    fn marked(&self) -> Vec<u32> {
        self.marks.iter().filter(|(_, v)| **v).map(|(k, _)| *k).collect()
    }

    /// 押したときの置き場所で、そろって検査に通っているスケールを数え直す(前に調べた結果は置き場所を変える前のものかも
    /// しれず、それで「足りないスケールなし」と判断すると、確認なしで何 GB もダウンロードし始める)。
    ///
    /// 今の置き場所にあるスケールをワーカーで数え、終わったら `then` の処理へ進む(画面のスレッドで数えると、切れた
    /// ネットワークドライブや眠っているディスクで、画面が何十秒も固まる)
    fn count_scales(&mut self, host: Host, then: fn(Vec<u32>) -> Action) {
        let dir = self.index_dir();
        self.bg(host, tr("置き場所を調べています...", "Checking the folder..."), LogTo::Env, move |job| {
            let have = survey::survey(&dir).index.scales;
            if !job.cancelled() {
                job.send(Msg::Next(then(have)));
            }
            String::new()
        });
    }

    /// 「必要なスケールを選ぶ」
    pub fn recommend(&mut self, host: Host) {
        let focal = self.s.focal.trim().parse::<f64>();
        let sensor = self.s.sensor.trim().parse::<f64>();
        let (Ok(focal), Ok(sensor)) = (focal, sensor) else {
            self.info(
                host,
                tr(
                    "焦点距離とセンサー横幅 [mm] を入れてください。\n例: 焦点距離 800、センサー横幅 7.4 (1/1.8 型)\n分からなければ、画像 1 枚を解析すると下に「逆算した焦点距離」が出ます。\n\n[解析] タブで画像を選んでおくと、切り出した縦横も見て選びます。",
                    "Enter the focal length and sensor width [mm].\nExample: focal length 800, sensor width 7.4 (1/1.8 inch)\nIf you don't know them, analyze one image and the \"back-calculated focal length\" will appear below.\n\nIf you select an image on the [Analyze] tab beforehand, its width and height are also taken into account.",
                ),
            );
            return;
        };
        let dir = self.index_dir();
        let path = self.s.image.trim().to_string();
        self.bg(host, tr("画角を調べています...", "Working out the field of view..."), LogTo::Env, move |job| {
            let log = |l: &str| job.log(l);
            // 押したときの置き場所で数え直す(前に調べた結果は置き場所を変える前のものかもしれない)
            let have = survey::survey(&dir).index.scales;
            let Some(fov_w) = zahyou_net::fov_arcmin(focal, sensor) else {
                log(tr(
                    "焦点距離とセンサー横幅から画角を出せません (0 や数でない値)。",
                    "Cannot work out the field of view from the focal length and sensor width (zero or not a number).",
                ));
                return tr("焦点距離とセンサー横幅を確かめてください。", "Please check the focal length and sensor width.").into();
            };
            let mut fov_h = None;
            if !path.is_empty() && Path::new(&path).exists() {
                match bridge::image_size(Path::new(&path)) {
                    Ok((nx, ny)) => {
                        let h = fov_w * ny as f64 / nx as f64;
                        fov_h = Some(h);
                        log(&trf!(
                            "画像 {nx} x {ny} 画素 → 画角 {fov_w:.1}′ x {h:.1}′",
                            "Image {nx} x {ny} pixels → FOV {fov_w:.1}′ x {h:.1}′"
                        ));
                        if nx.max(ny) as f64 >= 1.8 * nx.min(ny) as f64 {
                            log(&trf!(
                                "  縦横比が大きいので、短辺 {:.1}′ に合うスケールも入れます。",
                                "  The aspect ratio is large, so scales matching the short side ({:.1}′) are included too.",
                                fov_w.min(h)
                            ));
                        }
                    }
                    Err(_) => log(tr(
                        "画像の大きさを読めませんでした (LoadError)。横幅だけで選びます。",
                        "Could not read the image size (LoadError). Selecting from the width only.",
                    )),
                }
            } else {
                log(&trf!(
                    "⚠️ 横幅の画角 {fov_w:.1}′ だけで選びます。必要なスケールは短いほうの辺で決まるので、[解析] タブで画像を選んでから押し直してください。",
                    "⚠️ Selecting from the width FOV ({fov_w:.1}′) only. The scales you need depend on the shorter side, so select an image on the [Analyze] tab and press the button again."
                ));
            }
            let want = zahyou_net::recommend_scales(fov_w, fov_h);
            let need: Vec<u32> = want.iter().copied().filter(|s| !have.contains(s)).collect();
            let mb = zahyou_net::scales_mb(&need) as f64;
            log(&trf!("  必要なスケール {}", "  Scales needed: {}", survey::list_repr(&want)));
            let need_s = if need.is_empty() { tr("なし", "none").to_string() } else { survey::list_repr(&need) };
            log(&trf!("  まだ無いのは {need_s} (約 {:.1} GB)", "  Still missing: {need_s} (about {:.1} GB)", mb / 1024.0));
            job.send(Msg::Marks(need.clone()));
            if need.is_empty() {
                tr("必要なスケールはすべてそろっています。", "All the scales you need are already installed.").into()
            } else {
                trf!(
                    "スケール {} 個にチェックを入れました (約 {:.1} GB)",
                    "Checked {} scales (about {:.1} GB)",
                    need.len(),
                    mb / 1024.0
                )
            }
        });
    }

    /// 「おすすめをまとめてダウンロード」
    pub fn download_recommended(&mut self, host: Host) {
        self.count_scales(host, Action::RecommendedCounted);
    }

    /// 「おすすめをまとめてダウンロード」の続き(have = 今あるスケール)
    fn recommended_counted(&mut self, host: Host, have: &[u32]) {
        let want = zahyou_net::recommended_scales();
        let need: Vec<u32> = want.iter().copied().filter(|s| !have.contains(s)).collect();
        let before = self.marks.clone();
        for (k, v) in self.marks.iter_mut() {
            *v = need.contains(k);
        }
        let minfov = survey::g(zahyou_net::RECOMMENDED_MIN_FOV);
        if need.is_empty() {
            self.log_env_line(&trf!(
                "おすすめのスケール (画角 {minfov}′ 以上) はすべてそろっています。",
                "All recommended scales (FOV {minfov}′ or more) are already installed."
            ));
            self.status = tr("おすすめのスケールはすべてそろっています。", "All recommended scales are already installed.").into();
            return;
        }
        let mb = zahyou_net::scales_mb(&need) as f64;
        self.log_env_line(&trf!("おすすめのスケール {}", "Recommended scales: {}", survey::list_repr(&want)));
        self.log_env_line(&trf!("  まだ無いのは {} (約 {:.1} GB)", "  Still missing: {} (about {:.1} GB)", survey::list_repr(&need), mb / 1024.0));
        let q = trf!(
            "画角 {minfov}′ 以上をぜんぶそろえます。\n足りないスケール {} 個 / 約 {:.1} GB を\n{} へダウンロードします。よろしいですか?\n\n回線にもよりますが、数十分かかります。\n途中で中止しても、次に押せば続きから再開します。",
            "This will install every scale with a FOV of {minfov}′ or more.\nIt will download {} missing scales (about {:.1} GB) to\n{}. Continue?\n\nThis can take tens of minutes depending on your connection.\nIf you stop partway, pressing the button again resumes where it left off.",
            need.len(),
            mb / 1024.0,
            self.index_dir().display()
        );
        if !self.ask(host, &q) {
            // やめたらチェックも押す前に戻す(残すと、続けて「まとめて準備する」を押したときにそのスケールをダウンロードする)
            self.marks = before;
            self.status = tr("やめました。", "Cancelled.").into();
            return;
        }
        self.start_download(host, need);
    }

    /// 「選んだスケールをダウンロード」
    pub fn download_index(&mut self, host: Host) {
        let scales = self.marked();
        if scales.is_empty() {
            self.info(host, tr("ダウンロードするスケールにチェックを入れてください。", "Check the scales you want to download."));
            return;
        }
        let mb = zahyou_net::scales_mb(&scales) as f64;
        let q = trf!(
            "スケール {} 個 / 約 {:.1} GB を\n{} へダウンロードします。よろしいですか?\n\n途中で中止しても、次に押せば続きから再開します。",
            "This will download {} scales (about {:.1} GB) to\n{}. Continue?\n\nIf you stop partway, pressing the button again resumes where it left off.",
            scales.len(),
            mb / 1024.0,
            self.index_dir().display()
        );
        if !self.ask(host, &q) {
            return;
        }
        self.start_download(host, scales);
    }

    /// 「クロスマッチ表をダウンロード」
    pub fn download_gaia_table(&mut self, host: Host) {
        let src = zahyou_net::table_source();
        if src.size == 0 {
            self.info(
                host,
                tr(
                    "このバージョンの zahyou には、ダウンロードするクロスマッチ表がまだありません。",
                    "This version of zahyou has no crossmatch table to download yet.",
                ),
            );
            return;
        }
        let dir = self.index_dir();
        let q = trf!(
            "クロスマッチ表 (Gaia DR4、約 {:.1} GB) を\n{} へダウンロードします。よろしいですか?\n\n\
             HIP・TYC・UCAC4・SAO・XZ・ZC の全部の星表番号から、ネットにつながずに星の位置を検索できるようになります。\n\
             途中で中止しても、次に押せば続きから再開します。\n\n\
             この表は Gaia DR4 (ESA/Gaia/DPAC) から作ったもので、CC BY-NC 3.0 IGO (非営利) の下で配っています。",
            "This will download the crossmatch table (Gaia DR4, about {:.1} GB) to\n{}. Continue?\n\n\
             It lets you look up star positions from any HIP, TYC, UCAC4, SAO, XZ or ZC catalog number without going online.\n\
             If you stop partway, pressing the button again resumes where it left off.\n\n\
             This table was built from Gaia DR4 (ESA/Gaia/DPAC) and is distributed under CC BY-NC 3.0 IGO (non-commercial).",
            src.size as f64 / 1e9,
            dir.display()
        );
        if !self.ask(host, &q) {
            return;
        }
        self.bg(host, tr("クロスマッチ表をダウンロードしています...", "Downloading the crossmatch table..."), LogTo::Env, move |job| {
            let log = |l: &str| job.log(l);
            let prog = |d: u64, t: u64| job.progress(d, t);
            let stop = || job.cancelled();
            let r = zahyou_net::fetch_table(&src, &dir, &prog, &stop, &log);
            job.send(Msg::Env(Box::new(survey::survey(&dir))));
            match r {
                Ok(_) => tr("クロスマッチ表を入れました。", "The crossmatch table is installed.").into(),
                Err(zahyou_net::NetError::Cancelled) => tr("中止しました (次に押せば続きから)。", "Stopped (press again to resume).").into(),
                Err(_) => tr(
                    "クロスマッチ表をダウンロードできませんでした。ログを見てください。",
                    "Could not download the crossmatch table. See the log.",
                )
                .into(),
            }
        });
    }

    fn start_download(&mut self, host: Host, scales: Vec<u32>) {
        let dir = self.index_dir();
        self.bg(host, tr("インデックスファイルをダウンロードしています...", "Downloading the index files..."), LogTo::Env, move |job| {
            bridge::release_indexes();
            let log = |l: &str| job.log(l);
            let prog = |d: u64, t: u64| job.progress(d, t);
            let stop = || job.cancelled();
            let r = zahyou_net::fetch_index(&survey::names_of(&scales), &dir, &prog, &stop, &log);
            let st = survey::survey(&dir);
            let ready = st.ready;
            job.send(Msg::Env(Box::new(st)));
            if !r.ok && (r.cancelled || job.cancelled()) {
                tr("中止しました。", "Stopped.").into()
            } else if !r.ok {
                tr("ダウンロードできなかったファイルがあります。ログを見てください。", "Some files could not be downloaded. See the log.").into()
            } else if ready {
                tr("インデックスファイルを入れました。", "The index files are installed.").into()
            } else {
                tr("ダウンロードは終わりましたが、まだ足りません。", "The download finished, but some files are still missing.").into()
            }
        });
    }

    /// 「まとめて準備する」(Python の _prepare_all)
    ///
    /// スケールにチェックを入れてあればそのスケールを、無ければおすすめのスケール(画角 4′ 以上)をそろえる。そろっていれば検査だけ。
    /// ダウンロードするスケールがあるときは、チェックの有無にかかわらず押したときの置き場所で数え直して容量を見せて聞く。
    /// 聞いたスケールより多く足りなくなっていたら(聞いている間に消したなど)、ワーカーはダウンロードせずに止める。
    pub fn prepare_all(&mut self, host: Host) {
        self.count_scales(host, Action::PrepareCounted);
    }

    /// 「まとめて準備する」の続き(have = 今あるスケール)
    fn prepare_counted(&mut self, host: Host, have: &[u32]) {
        let scales = self.marked();
        let need = survey::need_scales(&scales, have);
        if !need.is_empty() {
            let mb = zahyou_net::scales_mb(&need) as f64;
            let head = if scales.is_empty() {
                trf!(
                    "スケールが選ばれていないので、おすすめ (画角 {}′ 以上) をそろえます。\n",
                    "No scales are selected, so the recommended set (FOV {}′ or more) will be installed.\n",
                    survey::g(zahyou_net::RECOMMENDED_MIN_FOV)
                )
            } else {
                tr("チェックを入れたスケールをそろえます。\n", "The scales you checked will be installed.\n").to_string()
            };
            let q = trf!(
                "{head}足りないスケール {} 個 / 約 {:.1} GB を\n{} へダウンロードします。よろしいですか?\n\n(スケールは下のチェックか「必要なスケールを選ぶ」で指定できます。\n途中で中止しても、次に押せば続きから再開します)",
                "{head}It will download {} missing scales (about {:.1} GB) to\n{}. Continue?\n\n(You can choose the scales with the checkboxes below or with \"Select needed scales\".\nIf you stop partway, pressing the button again resumes where it left off.)",
                need.len(),
                mb / 1024.0,
                self.index_dir().display()
            );
            if !self.ask(host, &q) {
                self.status = tr("やめました。", "Cancelled.").into();
                return;
            }
        }
        let dir = self.index_dir();
        self.bg(host, tr("準備しています...", "Setting up..."), LogTo::Env, move |job| {
            bridge::release_indexes();
            let log = |l: &str| job.log(l);
            let prog = |d: u64, t: u64| job.progress(d, t);
            let stop = || job.cancelled();
            let st = survey::prepare_all(&dir, &scales, Some(&need), &log, &prog, &stop);
            let ready = st.ready;
            job.send(Msg::Env(Box::new(st)));
            if job.cancelled() {
                tr("中止しました。", "Stopped.").into()
            } else if ready {
                tr("準備できました。オフライン解析できます。", "Setup is done. Offline analysis is available.").into()
            } else {
                tr("まだ足りません。ログを見てください。", "Not ready yet. See the log.").into()
            }
        });
    }

    // ============================================================ 更新 ===
    pub fn check_update(&mut self, host: Host) {
        self.update_msg = tr("確認しています...", "Checking...").into();
        self.bg(host, tr("更新を確認しています...", "Checking for updates..."), LogTo::Run, move |job| {
            let exe = std::env::current_exe().unwrap_or_default();
            let stop = || job.cancelled();
            let chk = zahyou_net::check_update(&exe, APP_VER, &stop);
            let msg = chk.message.clone();
            job.send(Msg::Update(Box::new(chk), false));
            msg
        });
    }

    fn show_update(&mut self, chk: zahyou_net::UpdateCheck, quiet: bool) {
        let available = chk.state == zahyou_net::UpdateState::Available;
        self.update_msg = chk.message.clone();
        self.update_can_apply = available;
        if available {
            if let Some(why) = &chk.blocked {
                self.update_msg = format!("{}  {why}", chk.message);
                self.update_can_apply = false;
            }
            if quiet {
                self.status = trf!(
                    "{}  ［使い方］タブから更新できます。",
                    "{}  You can update from the [Help] tab.",
                    chk.message
                );
            }
        }
        self.update_state = Some(chk);
    }

    pub fn apply_update(&mut self, host: Host) {
        let rel = match &self.update_state {
            Some(st) if st.state == zahyou_net::UpdateState::Available => st.release.clone(),
            _ => None,
        };
        let Some(rel) = rel else {
            self.info(host, tr("先に「更新を確認」を押してください。", "Press \"Check for updates\" first."));
            return;
        };
        let q = trf!(
            "{}（{} 版）に入れ替えます。\n\n  1. 新しい zahyou.exe をダウンロードします（{:.0} MB）\n  2. 中身を確かめます（SHA256）\n  3. zahyou を閉じて入れ替え、起動し直します\n\nいまのバージョンは zahyou.exe.old に名前を変えておき、次に起動したときに消します。\n設定と、覚えた座標はそのまま引き継がれます。",
            "This will replace the current version with {} (version {}).\n\n  1. Download the new zahyou.exe ({:.0} MB)\n  2. Verify its contents (SHA256)\n  3. Close zahyou, replace it, and restart\n\nThe current version is renamed to zahyou.exe.old and deleted the next time zahyou starts.\nYour settings and remembered coordinates are carried over.",
            rel.tag,
            rel.updated,
            rel.size as f64 / 1e6
        );
        if !self.ask(host, &q) {
            return;
        }
        // 新しい exe はワーカーがその場で起動し、起動して 0.3 秒ほどで gui.json を読む。それより前に保存しておく
        // (update.rs の約束。QuitForUpdate を受けてからの保存だけだと、画面のスレッドがダイアログなどで止まって
        // いるときに新しいほうが古い設定で起動する)。QuitForUpdate での保存は、そのあとの編集のために残す
        self.save_settings();
        self.tab = TopTab::Run;
        self.out_tab = ResultTab::Log; // こちらからの切り替え(v6 はここで好みを「ログ」に上書きしていた)
        self.bg(host, tr("更新しています...", "Updating..."), LogTo::Run, move |job| {
            let log = |l: &str| job.log(l);
            log(&"=".repeat(56));
            log(&trf!("更新: {} ({} 版)", "Update: {} (version {})", rel.tag, rel.updated));
            let exe = match std::env::current_exe() {
                Ok(e) => e,
                Err(e) => {
                    log(&trf!("動いている exe の場所が分かりません ({e})", "Cannot find the location of the running exe ({e})"));
                    return tr("更新をやめました。", "Update cancelled.").into();
                }
            };
            let prog = |d: u64, t: u64| job.progress(d, t);
            let stop = || job.cancelled();
            let new = match zahyou_net::download_update(&rel, &exe, &prog, &stop, &log) {
                Ok(p) => p,
                Err(e) => {
                    log(&format!("  {e}"));
                    return tr("更新をやめました。", "Update cancelled.").into();
                }
            };
            let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
            match zahyou_net::apply_update(&exe, &new, Some(&args), &log) {
                Ok(_) => {
                    job.send(Msg::QuitForUpdate);
                    tr("入れ替えています...", "Replacing...").into()
                }
                Err(e) => {
                    log(&format!("  {e}"));
                    tr("入れ替えられませんでした。", "Could not replace the exe.").into()
                }
            }
        });
    }

    // ============================================================ 1 フレーム ===
    /// 画面 1 枚ぶん(画面を出さない自己診断から。ダイアログの持ち主なし)
    pub fn frame(&mut self, ctx: &egui::Context) {
        self.frame_with(ctx, None);
    }

    /// 画面 1 枚ぶん。描き終えたら、頼まれた処理を host(本体のウィンドウ)を持ち主にして行う
    ///
    /// 途中で panic してもアプリを終わらせない: その処理だけをやめて、ログと errors.log に書いて続ける
    /// (受け止めないと、解いた結果もログも失って終わる)。続けて描けなければ、図を片付け、それでも描けなければ
    /// 知らせだけの画面にする。
    pub fn frame_with(&mut self, ctx: &egui::Context, host: Host) {
        if let Err(e) = worker::guarded(|| self.pump()) {
            self.ui_failed(tr("画面の更新", "Updating the window"), e);
        }
        self.on_gpu_errors(ctx, super::errors::take_gpu_errors());
        if self.draw_failures >= DRAW_FAILURES_STOP {
            self.stopped_screen(ctx);
        } else {
            match worker::guarded(|| self.draw(ctx)) {
                Ok(()) => self.draw_failures = 0,
                Err(e) => {
                    self.draw_failures += 1;
                    self.ui_failed(tr("画面の描画", "Drawing the window"), e);
                    if self.draw_failures == DRAW_FAILURES_DROP_FIGURES {
                        self.clear_figures();
                        self.out_tab = ResultTab::Log;
                    }
                    ctx.request_repaint();
                }
            }
        }
        if self.run_actions(host) {
            // 処理が変えた状態(ログ・タブ・busy)を次の 1 枚で描く
            ctx.request_repaint();
        }
        if self.busy || self.quit_at.is_some() {
            ctx.request_repaint_after(Duration::from_millis(60));
        }
    }

    /// GPU のエラーを受けたとき。使えないテクスチャーを貼ろうとしたフレームは丸ごと捨てられるので、図を出したままだと
    /// 画面が何も描かれなくなる。図を閉じて、理由の出ているログのタブにする
    pub fn on_gpu_errors(&mut self, ctx: &egui::Context, gpu_errors: Vec<String>) {
        if !gpu_errors.is_empty() && self.figs.iter().any(Option::is_some) {
            self.clear_figures();
            self.out_tab = ResultTab::Log;
            self.status = tr("描画のエラーのため、図を閉じました。ログを見てください。", "The figures were closed because of a rendering error. See the log.").into();
            ctx.request_repaint();
        }
        for e in gpu_errors {
            self.log_run_line("");
            self.log_run_line(&trf!("⚠️ 描画のエラー: {e}", "⚠️ Rendering error: {e}"));
            if let Some(l) = super::errors::where_logged() {
                self.log_run_line(&l);
            }
        }
    }

    /// 頼まれた処理を順に行う。1 つでもあれば真
    pub fn run_actions(&mut self, host: Host) -> bool {
        let acts = std::mem::take(&mut self.actions);
        let any = !acts.is_empty();
        for a in acts {
            if let Err(e) = worker::guarded(|| self.perform(a, host)) {
                self.ui_failed(tr("ボタンの処理", "Handling the button"), e);
            }
        }
        any
    }

    /// 頼まれた処理が残っているか
    #[cfg(test)]
    pub fn has_actions(&self) -> bool {
        !self.actions.is_empty()
    }

    /// 画面のスレッドで受け止めた panic を、ログとステータスバーに出す
    fn ui_failed(&mut self, what: &str, (msg, detail): (String, Vec<String>)) {
        let text = format!("{msg}\n{}", detail.join("\n"));
        if self.ui_error.0 == text {
            self.ui_error.1 = self.ui_error.1.saturating_add(1);
        } else {
            self.ui_error = (text, 1);
        }
        self.status = tr("エラーが起きました。ログを見てください。", "An error occurred. See the log.").into();
        if self.ui_error.1 > UI_ERROR_LOG_MAX {
            return; // 毎フレーム同じエラーが続くとき、ログを埋めない
        }
        self.log_run_line("");
        self.log_run_line(&trf!(
            "❌ {what}の途中でエラーが起きたため、この処理をやめました。zahyou はこのまま使えます。",
            "❌ {what}: an error occurred, so this operation was stopped. You can keep using zahyou."
        ));
        self.log_run_line(&format!("   {msg}"));
        for l in detail.iter().take(4) {
            self.log_run_line(&format!("   {l}"));
        }
        if let Some(l) = super::errors::where_logged() {
            self.log_run_line(&l);
        }
    }

    /// 続けて描けなかったときの画面(知らせと、初めの状態に戻すボタンだけ)
    fn stopped_screen(&mut self, ctx: &egui::Context) {
        let mut reset = false;
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(20.0);
            ui.label(tr(
                "画面を描く途中でエラーが続いたため、描画を止めました。",
                "Drawing was stopped because errors kept occurring while drawing the window.",
            ));
            ui.add_space(8.0);
            ui.label(&self.ui_error.0);
            if let Some(l) = super::errors::where_logged() {
                ui.label(l.trim());
            }
            ui.add_space(12.0);
            reset = ui.button(tr("画面を初めの状態に戻す", "Reset the window")).clicked();
        });
        if reset {
            self.clear_figures();
            self.log_run.clear();
            self.log_env.clear();
            self.tab = TopTab::Run;
            self.out_tab = ResultTab::Log;
            self.draw_failures = 0;
            ctx.request_repaint();
        }
    }

    /// 画面 1 枚ぶんの描画(部品を並べる)
    fn draw(&mut self, ctx: &egui::Context) {
        #[cfg(test)]
        if self.test_draw_panics > 0 {
            self.test_draw_panics -= 1;
            panic!("試験のエラー");
        }
        self.take_dropped(ctx);
        self.placed.clear();
        self.window_rect = ctx.content_rect();
        if ctx.input(|i| i.viewport().close_requested()) {
            self.save_settings();
        }
        self.bottom_bar(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(self.th.bg).inner_margin(egui::Margin { left: 8, right: 8, top: 8, bottom: 0 }))
            .show(ctx, |ui| {
                let tabs = [
                    (TopTab::Run, tr("  解析  ", "  Analyze  ")),
                    (TopTab::Env, tr("  準備  ", "  Setup  ")),
                    (TopTab::Help, tr("  使い方  ", "  Help  ")),
                ];
                if let Some(t) = super::widgets::tab_strip(ui, self.th, self.tab, &tabs, true) {
                    self.tab = t;
                }
                ui.add_space(8.0);
                match self.tab {
                    TopTab::Run => self.run_tab(ui),
                    TopTab::Env => self.env_tab(ui),
                    TopTab::Help => self.help_tab(ui),
                }
            });
        self.frames += 1;
        if self.first_frame_ms.is_none() {
            let ms = crate::process_elapsed_ms();
            self.first_frame_ms = Some(ms);
            crate::FRAME_SHOWN.store(true, Ordering::Relaxed);
            // v6 は「準備できました」を出そうとして、直後に空の一言で上書きしていた(gui.md 7.1)
            if self.status.is_empty() {
                let font = self.fonts.ui.as_deref().map(|f| f.split(" (").next().unwrap_or(f).to_string());
                self.status = trf!(
                    "準備できました ({:.1} 秒 / フォント: {})",
                    "Ready ({:.1} s / font: {})",
                    ms / 1000.0,
                    font.as_deref().unwrap_or(tr("日本語フォントなし", "no Japanese font"))
                );
            }
        }
    }

    /// 下のバー(状態表示・進み具合・配色ボタン)
    fn bottom_bar(&mut self, ctx: &egui::Context) {
        let th = self.th;
        let resp = egui::TopBottomPanel::bottom("bar")
            .frame(egui::Frame::new().fill(th.bg).inner_margin(egui::Margin::symmetric(10, 4)))
            .show_separator_line(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let label = if self.s.theme == super::theme::ThemeName::Dark {
                        zahyou_i18n::tr("☀ 明るく", "☀ Light")
                    } else {
                        zahyou_i18n::tr("🌙 暗く", "🌙 Dark")
                    };
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let b = ui.add(egui::Button::new(label).min_size(egui::vec2(88.0, 0.0)));
                        if b.clicked() {
                            self.toggle_theme();
                        }
                        self.placed.push(Placed { name: "配色ボタン".into(), rect: b.rect, frame: self.window_rect });
                        ui.add_space(6.0);
                        // 言語のプルダウン(配色ボタンの左隣。名前はどちらの言語の画面でも「日本語」「English」)
                        let mut lang = self.s.lang;
                        let c = egui::ComboBox::from_id_salt("lang")
                            .selected_text(lang.label())
                            .width(84.0)
                            .show_ui(ui, |ui| {
                                for l in [zahyou_i18n::Lang::Ja, zahyou_i18n::Lang::En] {
                                    ui.selectable_value(&mut lang, l, l.label());
                                }
                            });
                        if lang != self.s.lang {
                            self.set_lang(lang);
                        }
                        self.placed.push(Placed { name: "言語のプルダウン".into(), rect: c.response.rect, frame: self.window_rect });
                        ui.add_space(10.0);
                        let (value, since) = match self.progress {
                            Progress::Idle => (Some(0.0), None),
                            Progress::Busy(t0) => (None, Some(t0)),
                            Progress::Det(d, t) => (Some(if t > 0 { d as f32 / t as f32 } else { 0.0 }), None),
                        };
                        super::widgets::progress_bar(ui, th, 220.0, value, since);
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.add(egui::Label::new(egui::RichText::new(&self.status).color(th.muted)).truncate());
                        });
                    });
                });
            });
        self.placed.push(Placed { name: "下のバー".into(), rect: resp.response.rect, frame: self.window_rect });
    }
}

impl eframe::App for ZahyouApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.frame_with(ctx, Some(frame));
        super::shot::after_frame(self, ctx);
        // 描画の途中(この関数の外)で止まっても、入力欄の値が残るように覚えておく(main が開き直す前に保存する)
        if !self.opts.no_save && self.remembered.as_ref() != Some(&self.s) {
            self.remembered = Some(self.s.clone());
            super::settings::remember(&self.s);
        }
        // GPU のデバイスが失われたら(ドライバーの更新・リセット)、このウィンドウにはもう描けない。
        // 閉じて、main が同じ入力のまま開き直す
        if super::errors::gpu_lost() && !self.closing_for_gpu {
            self.closing_for_gpu = true;
            self.save_settings();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if self.opts.debug_lose_gpu.is_some_and(|n| n == self.frames)
            && let Some(rs) = frame.wgpu_render_state()
        {
            rs.device.destroy();
            // 失われた知らせは、デバイスの poll の中で届く
            let _ = rs.device.poll(eframe::wgpu::PollType::Poll);
            ctx.request_repaint();
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        super::errors::window_closed();
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.th.bg.to_normalized_gamma_f32()
    }
}

/// 図の内側のタブの番号
pub fn fig_index(t: ResultTab) -> Option<usize> {
    match t {
        ResultTab::Orig => Some(0),
        ResultTab::NorthUp => Some(1),
        ResultTab::Log => None,
    }
}

/// ログに 1 行足す。絵文字の異体字セレクター U+FE0F(「⚠️」の後ろ半分)は取り除く: egui の既定のフォントにも
/// Consolas にも字形が無く □ になる(HackGen が無い PC の等幅の欄)。字そのもの(⚠)は残るので意味は変わらない。
fn push_log_text(buf: &mut String, s: &str) {
    buf.extend(s.chars().filter(|&c| c != '\u{FE0F}'));
    buf.push('\n');
}

#[cfg(test)]
mod result_memory_tests {
    use super::*;

    /// 小さな図 1 枚(画面の形と元の図)。テストの手元にも Arc を 1 つずつ残す
    fn small_out() -> FigureOut {
        let (w, h) = (40usize, 30usize);
        let img = zahyou_image::Image2D::new(w, h, vec![10.0f32; w * h]).unwrap();
        let s = 2.0 / 3600.0;
        let wcs = zahyou_wcs::Wcs::tan(zahyou_wcs::radec_to_xyz(61.9, 41.97), [19.5, 14.5], [[-s, 0.0], [0.0, s]]);
        let f = zahyou_plot::figure_original(&img, &wcs, &[], None, false, false).unwrap();
        FigureOut { scene: Arc::new(bridge::figure_to_scene(&f)), source: Arc::new(f) }
    }

    #[test]
    fn 図を消したら前の結果を握らない() {
        super::super::settings::override_path(std::env::temp_dir().join("zahyou-test-cancel.json"));
        let ctx = egui::Context::default();
        let opts = Options { headless: true, debug_wcs: None, no_startup_checks: true, no_save: true, ..Default::default() };
        let mut app = ZahyouApp::new(&ctx, Default::default(), opts);
        // 解けた結果: 表示している間は figs・fig_src だけが持ち、clear_figures() で手放す
        // (以前は last_result が前の結果を次の結果まで握っていて、ここで参照が 2 になっていた)
        let mine = small_out();
        let r = ResultView { solved: true, status: "解析できました".into(), figures: vec![mine.clone()], ..Default::default() };
        app.show_result(r);
        assert!(app.figs[0].is_some() && app.fig_src[0].is_some());
        app.clear_figures();
        assert_eq!(Arc::strong_count(&mine.scene), 1, "シーンをまだ誰かが持っている");
        assert_eq!(Arc::strong_count(&mine.source), 1, "元の図をまだ誰かが持っている");
        // 中止・解けなかった結果は表示しないので、受け取ったらすぐ手放す
        for (solved, cancelled) in [(false, true), (false, false)] {
            let mine = small_out();
            app.show_result(ResultView { solved, cancelled, figures: vec![mine.clone()], ..Default::default() });
            assert!(app.figs[0].is_none());
            assert_eq!(Arc::strong_count(&mine.scene), 1, "solved={solved} cancelled={cancelled}");
            assert_eq!(Arc::strong_count(&mine.source), 1, "solved={solved} cancelled={cancelled}");
        }
    }
}

#[cfg(test)]
mod log_text_tests {
    #[test]
    fn 異体字セレクターを落とす() {
        let mut b = String::new();
        super::push_log_text(&mut b, "⚠\u{FE0F} 目標の座標が無い");
        super::push_log_text(&mut b, "  ✅ 解析成功 (ディープ検出)");
        assert_eq!(b, "⚠ 目標の座標が無い\n  ✅ 解析成功 (ディープ検出)\n");
    }
}
