//! [使い方] タブ: 更新の枠と短い手引き。

use eframe::egui::{self, RichText};
use zahyou_i18n::{tr, trf};

use super::app::{APP_NAME, Action, ZahyouApp};
use super::fonts::{self, pt};
use super::settings::settings_dir;
use super::theme::Theme;
use super::widgets::{self, Placed};
use crate::APP_VER;

pub const REPO_URL: &str = "https://github.com/Akashi3060/zahyou";

/// 同梱しているソフトウェアの表示(rs/THIRD-PARTY-NOTICES.md。rs/tools/gen_notices.py が作る)。
///
/// exe だけを配っても(更新も exe の入れ替えだけ)表示が一緒に届くよう、exe に埋め込んで
/// ［使い方］タブで読めるようにする。約 200 KB(13 MB の exe の 1.5% ほど)。
pub const THIRD_PARTY_NOTICES: &str = include_str!("../../../THIRD-PARTY-NOTICES.md");

/// 文字の幅(等幅の桁数): 英数字は 1、それ以外(日本語・記号)は 2 と数える
fn char_cols(c: char) -> usize {
    if c.is_ascii() { 1 } else { 2 }
}

/// 文を幅 cols 桁で折り返して行に分ける(なるべく空白のところで切る)。どの行も元の文の一部を指す
fn wrap_lines(text: &str, cols: usize) -> Vec<&str> {
    let cols = cols.max(20);
    let mut out = Vec::new();
    for line in text.lines() {
        let mut rest = line;
        loop {
            // rest の先頭から cols 桁に収まるところまで
            let mut w = 0;
            let mut cut = rest.len();
            let mut space = None;
            for (i, c) in rest.char_indices() {
                let cw = char_cols(c);
                if w + cw > cols && i > 0 {
                    cut = i;
                    break;
                }
                w += cw;
                if c == ' ' {
                    space = Some(i + c.len_utf8());
                }
            }
            if cut >= rest.len() {
                out.push(rest);
                break;
            }
            // 後ろ半分に空白があれば、そこで切る(語の途中で切らない)
            if let Some(sp) = space
                && sp > cut / 2
                && sp < cut
            {
                cut = sp;
            }
            out.push(&rest[..cut]);
            rest = &rest[cut..];
        }
    }
    out
}

/// 表示を幅 cols 桁で折り返した行。幅が変わらない間は前の結果を使う(画面のスレッドだけが呼ぶ)
fn notices_wrapped(cols: usize) -> std::rc::Rc<Vec<&'static str>> {
    type Cache = std::cell::RefCell<Option<(usize, std::rc::Rc<Vec<&'static str>>)>>;
    thread_local! {
        static CACHE: Cache = const { std::cell::RefCell::new(None) };
    }
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if let Some((k, v)) = c.as_ref()
            && *k == cols
        {
            return v.clone();
        }
        let v = std::rc::Rc::new(wrap_lines(THIRD_PARTY_NOTICES, cols));
        *c = Some((cols, v.clone()));
        v
    })
}

/// 同梱しているソフトウェアの表示の欄。既定は閉じておき、開いたときは見えている行だけを描く
/// (全部で約 3,600 行あるので、毎フレーム全行を並べると重い)。
///
/// 文は等幅で、欄の幅に合わせて自分で折り返す。横のスクロールにしないのは、入れ子のスクロールの欄の
/// 横のつまみを、egui が外側の欄の下端へ寄せて描くため(この欄が外側の欄の見えている範囲より下にあっても、
/// 外側の欄の下端に横のつまみが浮いて見える)。
fn notices_view(ui: &mut egui::Ui, th: &Theme) {
    let title = RichText::new(tr("同梱しているソフトウェアの表示 (THIRD-PARTY-NOTICES.md)", "Bundled software notices (THIRD-PARTY-NOTICES.md)")).color(th.ink);
    egui::CollapsingHeader::new(title).id_salt("third_party_notices").default_open(false).show(ui, |ui| {
        ui.horizontal(|ui| {
            widgets::muted(ui, th, tr("配布物の THIRD-PARTY-NOTICES.md と同じ文です。", "Same text as THIRD-PARTY-NOTICES.md in the distribution."));
            if ui.button(tr("全文をコピー", "Copy all")).clicked() {
                ui.ctx().copy_text(THIRD_PARTY_NOTICES.to_string());
            }
        });
        let font = egui::FontId::monospace(pt(9.0));
        // 1 行の高さ: 日本語の混じる行も英字だけの行も同じ高さで並べる(show_rows は行の高さが揃っている前提)
        let row_h = ui.painter().layout_no_wrap("Ag漢字".to_string(), font.clone(), th.ink).size().y.ceil().max(1.0);
        // 1 行の桁数: 枠の内側の幅(枠の余白とつまみの分を引く)を英数字 1 字の幅で割る
        let char_w = ui.painter().layout_no_wrap("0000000000".to_string(), font.clone(), th.ink).size().x / 10.0;
        let text_w = ui.available_width() - 8.0 - 2.0 - ui.spacing().scroll.allocated_width();
        let cols = if char_w > 0.5 { (text_w / char_w).floor().max(1.0) as usize } else { 100 };
        let lines = notices_wrapped(cols);
        let area = egui::ScrollArea::vertical().id_salt("third_party_notices_text").max_height(360.0).auto_shrink([false, true]);
        egui::Frame::new().fill(th.entry).stroke(egui::Stroke::new(1.0_f32, th.border)).inner_margin(egui::Margin::same(4)).show(ui, |ui| {
            ui.scope(|ui| {
                // つまみの色は widgets::scroll と同じにする(既定の色はチェックボックスの地と同じで見えにくい)
                {
                    let w = &mut ui.visuals_mut().widgets;
                    w.inactive.bg_fill = th.border;
                    w.hovered.bg_fill = th.muted;
                    w.active.bg_fill = th.accent;
                }
                ui.spacing_mut().item_spacing.y = 0.0;
                area.show_rows(ui, row_h, lines.len(), |ui, range| {
                    for i in range {
                        let Some(line) = lines.get(i) else { break };
                        // 見出し(# で始まる行)だけ色を変える
                        let color = if line.starts_with('#') { th.accent } else { th.ink };
                        let g = ui.painter().layout_no_wrap((*line).to_string(), font.clone(), color);
                        let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), row_h), egui::Sense::hover());
                        ui.painter().galley(rect.min, g, color);
                    }
                });
            });
        });
    });
}

/// 手引きの 1 行の種類(Tk の Text のタグ h / b / m に当たる)
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tag {
    Plain,
    Head,
    Bold,
    Muted,
    /// 同梱しているソフトウェアの表示(開け閉めできる欄。文は THIRD_PARTY_NOTICES)
    Notices,
}

/// 手引きの文(Python 版 v7 の文。WSL の手順は無い)
fn help_lines() -> Vec<(Tag, String)> {
    use Tag::*;
    let mut v: Vec<(Tag, String)> = Vec::new();
    let mut add = |t: Tag, s: &str| v.push((t, s.to_string()));
    add(Head, tr("使い方", "How to use"));
    add(Plain, tr("1. [解析] タブで「参照...」を押して、天体画像を選びます (ウィンドウへドラッグしても選べます)。", "1. On the [Analyze] tab, press \"Browse...\" and choose an image (you can also drag it onto the window)."));
    add(Plain, tr("   FITS / PNG / JPEG / TIFF が読めます。カラーでも動画キューブでも構いません。", "   FITS / PNG / JPEG / TIFF are supported. Color images and video cubes are fine too."));
    add(Plain, tr("2. 目標を指定します。天体名 (UCAC4 660-021020・Vega など) か、赤経・赤緯のどちらかです。", "2. Specify the target: either a star name (e.g. UCAC4 660-021020, Vega) or RA / Dec."));
    add(Plain, tr("3. 「解析を実行」を押します。", "3. Press \"Run analysis\"."));
    add(Plain, "");
    add(Head, tr("出た数字の読み方", "Reading the numbers"));
    add(Plain, tr("画面上部の 3 つが答えです。いま向いている点 (画像の中心) から目標まで、", "The three values at the top are the answer. They show how far to move"));
    add(Plain, tr("赤経方向と赤緯方向にどれだけ動かせばよいかを表しています。", "in RA and in Dec from the current pointing (the image center) to the target."));
    add(Plain, tr("図は 2 枚出ます。「撮影時の向き」は撮ったままの向き、「北が上」は", "Two figures are shown. \"Original\" keeps the orientation as shot; \"North up\""));
    add(Plain, tr("北を上・東を左にそろえたものです。赤道儀の軸操作と向きが揃います。", "puts north at the top and east on the left, matching the axes of an equatorial mount."));
    add(Plain, tr("水色の × が画像の中心、黄色の ○ が目標、赤い矢印が動かす向きです。", "The light-blue × is the image center, the yellow ○ is the target, and the red arrow is the direction to move."));
    add(Plain, tr("図はホイールで拡大・縮小、ドラッグで移動できます。「全体」で元に戻ります。", "Zoom the figure with the wheel and pan by dragging. \"Fit\" returns to the full view."));
    add(Plain, "");
    add(Head, tr("ネットが無いところで使う", "Using it without internet"));
    add(Plain, tr("オフラインで解くのに要るのは、インデックスファイル (画角ごとに分かれた index-*.fits) だけです。", "All you need to solve offline is the index files (index-*.fits, split by field of view)."));
    add(Plain, tr("星の並びから向きを割り出す計算は zahyou の中で行うので、", "The calculation that finds the orientation from the star pattern runs inside zahyou, so"));
    add(Bold, tr("ほかのソフトを入れる必要はありません。", "you do not need to install any other software."));
    add(Plain, tr("[準備] タブで「まとめて準備する」を押すと、足りないインデックスファイルをダウンロードして、", "On the [Setup] tab, press \"Set up everything\" to download the missing index files and"));
    add(Plain, tr("1 本ずつ中身 (途中で切れていないか) を確かめます。", "verify each one (that it is not cut off)."));
    add(Plain, tr("インデックスファイルは、望遠鏡の画角に合ったスケールだけあれば足ります。", "You only need the scales that match your telescope's field of view."));
    add(Plain, tr("  ・機材の数値が分からない  → 「おすすめをまとめてダウンロード」", "  - Equipment values unknown  -> \"Download the recommended set\""));
    add(Plain, tr("      画角 4' 以上をぜんぶ (約 9.5 GB)。たいていはこれで足ります。", "      Everything for fields of 4' and larger (about 9.5 GB). This is usually enough."));
    add(Plain, tr("  ・焦点距離が分かる        → 入れてから「必要なスケールを選ぶ」", "  - Focal length known       -> enter it, then \"Select needed scales\""));
    add(Plain, tr("      要るスケールだけに絞れるので、ずっと小さく済みます。", "      This narrows it to just the scales you need, so it is much smaller."));
    add(Muted, tr("途中で止めても、次に押せば続きからダウンロードを再開します。", "If you stop partway, pressing the button again resumes the download."));
    add(Plain, "");
    add(Head, tr("ネットにつながっているとき (オンライン解析)", "When you are online (online analysis)"));
    add(Plain, tr("[解析] の「方法」が「自動」なら、ネットがあれば先に nova.astrometry.net に問い合わせ、", "If Method on the [Analyze] tab is \"Auto\" and you are online, it first queries nova.astrometry.net,"));
    add(Plain, tr("解けなければ zahyou の中で解きます (オフライン)。問い合わせには API キーが要ります。", "and if that fails it solves inside zahyou (offline). The query needs an API key."));
    add(Plain, tr("キーは [解析] の「API キー」の欄に入っています。はじめは作者のキー (既定) が入っているので、", "The key is in the \"API key\" field on the [Analyze] tab. It starts out as the author's key (the default),"));
    add(Plain, tr("そのままで使えます。自分のキーを使うなら欄に貼り付けてください", "so you can use it as is. To use your own key, paste it into the field"));
    add(Plain, tr("(キーは nova.astrometry.net に登録すると、自分のページで見られます)。", "(after registering at nova.astrometry.net you can see your key on your own page)."));
    add(Plain, tr("欄は伏せ字で、「表示」で中身が見えます。「元に戻す」で既定のキーに戻ります。", "The field is masked; \"Show\" reveals it. \"Reset\" restores the default key."));
    add(Plain, tr("欄を空にすると、「自動」は問い合わせを飛ばして、はじめからオフラインで解きます。", "If you empty the field, \"Auto\" skips the query and solves offline from the start."));
    add(Plain, tr("「オンラインのみ」は欄が空だと始められません。", "\"Online only\" cannot start when the field is empty."));
    add(Plain, tr("nova.astrometry.net へ送るもの (送る前に確かめることはしません):", "What is sent to nova.astrometry.net (no confirmation is asked before sending):"));
    add(Plain, tr("  ・まず、検出した星の位置 (画像の中の座標の一覧) と画像の大きさ。", "  - First, the detected star positions (a list of coordinates in the image) and the image size."));
    add(Plain, tr("    目標の方向や画素スケールが分かっていれば、探す範囲の手がかりも送ります。", "    If the target direction or pixel scale is known, hints for the search range are sent too."));
    add(Plain, tr("  ・星の位置だけで解けなければ、画像ファイルそのもの (ファイル名も) を送ります。", "  - If the star positions alone do not solve it, the image file itself (with its file name) is sent."));
    add(Plain, tr("どちらも「公開しない」の指定 (publicly_visible = n) を付けて送ります。", "Both are sent with the \"do not make public\" setting (publicly_visible = n)."));
    add(Bold, tr("ただし、nova.astrometry.net に送ったものは第三者に見られることがあります", "Note, however, that what you send to nova.astrometry.net may be seen by third parties"));
    add(Plain, tr("(nova の仕組み上、一覧や画像ファイルからは完全には隠れない場合があります)。", "(because of how nova works, it may not be completely hidden from listings or the image file)."));
    add(Plain, tr("  ・nova のトップや画像の一覧、送ったものの詳細ページには出ません。", "  - It does not appear on nova's front page, image listings, or the detail page of what you sent."));
    add(Plain, tr("  ・nova の検索ページ・利用者のページには、送った時刻と API キーの持ち主のアカウント名が出ます。", "  - nova's search page and user pages show the time sent and the account name of the API key's owner."));
    add(Plain, tr("  ・番号が分かれば、解いた位置と向き・送った星の座標・星を点で描いた絵が見えます。", "  - Anyone who knows the job number can see the solved position and orientation, the star coordinates sent, and a picture of the stars as dots."));
    add(Plain, tr("星の位置だけで解けたときは、写真そのものは送りません。", "When the star positions alone are enough, the photo itself is not sent."));
    add(Plain, tr("送りたくないときは、「方法」を「オフラインのみ」にするか、API キーの欄を空にしてください。", "If you do not want to send anything, set Method to \"Offline only\" or empty the API key field."));
    add(Muted, tr("キーは設定 (下の置き場所の gui.json) に覚えます。", "The key is stored in the settings (gui.json in the folder below)."));
    add(Plain, "");
    add(Head, tr("天体名はオフラインでも使えます (2 回目から)", "Star names work offline too (from the second time)"));
    add(Plain, tr("天体名から座標を調べるにはネットが要りますが、一度調べた名前は", "Looking up coordinates from a star name needs the internet, but a name"));
    add(Plain, tr("この PC に記憶されます。自宅で一度実行しておけば、山の中でも", "you have looked up once is remembered on this PC. If you run it once at home,"));
    add(Plain, tr("同じ目標なら名前のまま使えます。", "you can use the same target by name even in the mountains."));
    add(Plain, tr("[準備] タブで「クロスマッチ表」(Gaia DR4) を入れておくと、", "If you install the \"crossmatch table\" (Gaia DR4) on the [Setup] tab,"));
    add(Plain, tr("HIP・TYC・UCAC4・SAO・XZ・ZC の星表番号は、初めてでも", "catalog numbers of HIP, TYC, UCAC4, SAO, XZ and ZC can be looked up"));
    add(Plain, tr("ネットなしで検索できます。", "without internet, even the first time."));
    add(Plain, tr("IAU が承認した星の固有名 (Sirius・Vega など。表記の揺れはそろえます) は、", "Proper names of stars approved by the IAU (Sirius, Vega, etc.; spelling variants are normalized)"));
    add(Plain, tr("クロスマッチ表が無くても、初めての名前をネットなしで使えます (一覧の座標を使います)。", "can be used for the first time without internet even without the crossmatch table (coordinates from the built-in list are used)."));
    add(Plain, tr("それ以外の初めての目標をオフラインで扱うときは、赤経・赤緯を直接入れてください。", "For any other first-time target offline, enter RA and Dec directly."));
    add(Plain, "");
    add(Head, tr("困ったとき", "Troubleshooting"));
    add(Plain, tr("・星が少ないと解けません。露出を伸ばすか、複数枚を重ねてください。", "- With too few stars it cannot be solved. Expose longer or stack several frames."));
    add(Plain, tr("・オフラインで解けないときは、[準備] タブの「解ける画角」を見て、", "- If offline solving fails, check \"Solvable field\" on the [Setup] tab"));
    add(Plain, tr("  その画角のスケールが入っているか確かめてください。", "  and make sure the scale for that field of view is installed."));
    add(Plain, tr("・焦点距離を入れると、探す範囲が狭まって速く確実になります。", "- Entering the focal length narrows the search, making it faster and more reliable."));
    add(Plain, tr("・解析が長引いたら「中止」を押してください。数秒で止まります。", "- If the analysis takes too long, press \"Stop\". It stops within a few seconds."));
    add(Plain, "");
    add(Head, tr("設定と記憶の置き場所", "Where settings and memory are stored"));
    add(Plain, tr("設定 (目標・焦点距離・配色・API キー) と、覚えた座標・画素スケールは", "Settings (target, focal length, colors, API key) and remembered coordinates and pixel scales"));
    add(Plain, tr("この PC の次の場所にあります。", "are in the following folder on this PC."));
    add(Plain, "");
    add(Bold, &format!("    {}", settings_dir().display()));
    add(Plain, "");
    add(Plain, tr("エクスプローラーのアドレス欄にそのまま貼り付けると開きます。", "Paste it into the File Explorer address bar to open it."));
    add(Plain, tr("(AppData は隠しフォルダーなので、たどっても出てきません)", "(AppData is a hidden folder, so you will not find it by browsing)"));
    add(Plain, tr("消しても解析には影響しません。設定が初期状態に戻るだけです。", "Deleting it does not affect analysis. Settings simply return to their defaults."));
    add(Plain, "");
    add(Head, tr("新しいバージョンに入れ替える / やめる", "Updating to a new version / uninstalling"));
    add(Plain, tr("上の「更新を確認」→「更新する」で入れ替えられます。", "Use \"Check for updates\" -> \"Update\" above to replace it."));
    add(Plain, tr("手で入れ替えるなら、新しい zahyou.exe を古いものに上書きするだけです。", "To replace it by hand, just overwrite the old zahyou.exe with the new one."));
    add(Plain, tr("設定も覚えた座標も引き継がれ、インデックスファイルはそのままで構いません。", "Settings and remembered coordinates carry over, and the index files can stay as they are."));
    add(Plain, tr("v6 から入れ替えたときに横に残る zahyou.exe.bak (v6 の exe、約 102 MB) は、", "The zahyou.exe.bak left beside it when you update from v6 (the v6 exe, about 102 MB)"));
    add(Plain, tr("このバージョンが動いたら消してかまいません。", "can be deleted once this version runs."));
    add(Plain, tr("v6 までに WSL へ入れた astrometry.net は、もう使いません。", "The astrometry.net you installed in WSL for v6 and earlier is no longer used."));
    add(Plain, tr("要らなければマニュアル 9 章の手順で消せます。", "If you do not need it, you can remove it by following chapter 9 of the manual."));
    add(Plain, tr("やめるときは、zahyou.exe と上の置き場所を消してください。", "To uninstall, delete zahyou.exe and the folder above."));
    add(Plain, tr("インデックスファイル (C:\\AstrometryData) は、使わないならフォルダーごと消せます。", "If you no longer use the index files (C:\\AstrometryData), you can delete the whole folder."));
    // β版の間だけ(正式版に上げれば出なくなる)。v7 のβ版のときの文。次のメジャーバージョンのβ版を出すときは書き直す
    // (テスト beta_版の間だけ更新の扱いを説明する がメジャーバージョンの食い違いで失敗する。docs/release-v7.md 2 節)
    if zahyou_net::update::prerelease_label(APP_VER).is_some() {
        add(Muted, tr("このバージョンは v7 のβ版です。上の「更新を確認」は、GitHub の Releases から", "This version is a v7 beta. \"Check for updates\" above looks in GitHub Releases for"));
        add(Muted, tr("次のβ版と v7 の正式版を探します。β版は v6 の「更新を確認」には出てきません。", "the next beta and the v7 release. Betas do not show up in v6's \"Check for updates\"."));
        add(Muted, tr("v6 に戻すときは、v6 の zahyou.exe を上書きしてください (API キーの欄の値は v6 では使いません)。", "To go back to v6, overwrite it with v6's zahyou.exe (v6 does not use the value in the API key field)."));
    }
    add(Plain, "");
    add(Head, tr("ライセンス", "License"));
    add(Plain, tr("zahyou 自身は MIT ライセンスです。自由に使って、書き換えて、", "zahyou itself is under the MIT License. You may use, modify,"));
    add(Plain, tr("配ってかまいません。著作権表示だけ残してください。", "and redistribute it freely; just keep the copyright notice."));
    add(Muted, tr("星の並びから向きを割り出す解き方は、Lang et al. (2010, AJ 139, 1782) の", "The method of finding orientation from the star pattern is our own rewrite for zahyou"));
    add(Muted, tr("論文をもとに zahyou 用に自前で書き直したものです。", "based on the paper by Lang et al. (2010, AJ 139, 1782)."));
    add(Muted, tr("astrometry.net のプログラム (コード) は含んでいません。", "It does not include any astrometry.net program code."));
    add(Muted, tr("インデックスファイルは Tycho-2 と Gaia DR2 から作られたもので、", "The index files are built from Tycho-2 and Gaia DR2,"));
    add(Muted, tr("この exe には同梱していません ([準備] タブが配布元からダウンロードします)。", "and are not bundled with this exe (the [Setup] tab downloads them from the distribution site)."));
    add(Muted, tr("Gaia のデータは CC BY-NC 3.0 IGO です (商用利用には ESA の許可が要ります)。", "Gaia data is CC BY-NC 3.0 IGO (commercial use requires ESA's permission)."));
    add(Muted, tr("この exe には Rust のライブラリと、画面の既定の書体 (Hack・Ubuntu・Noto Emoji ほか) が", "This exe contains Rust libraries and the default screen fonts (Hack, Ubuntu, Noto Emoji, etc.)."));
    add(Muted, tr("入っています。どれも MIT・Apache-2.0・BSD・SIL OFL などの許容型で、GPL・LGPL・MPL のものは含みません。", "All are under permissive licenses such as MIT, Apache-2.0, BSD and SIL OFL; none are GPL, LGPL or MPL."));
    add(Muted, tr("(リンクのときに入る GCC の実行時ライブラリは、GPL に「実行時ライブラリ例外」が付いたもので、", "(The GCC runtime library included at link time is GPL with the \"runtime library exception\","));
    add(Muted, tr(" exe の配り方には制限がかかりません。)", " which places no restrictions on how the exe is distributed.)"));
    add(Muted, tr("一覧と各ライセンスの本文は、下の「同梱しているソフトウェアの表示」を開くと読めます。", "The list and the full text of each license can be read by opening \"Bundled software notices\" below."));
    add(Notices, "");
    add(Plain, "");
    add(Muted, &trf!("{APP_NAME} {APP_VER}   Rust で書き直した版です (画面は egui)。", "{APP_NAME} {APP_VER}   Rewritten in Rust (GUI built with egui)."));
    v
}

impl ZahyouApp {
    pub fn help_tab(&mut self, ui: &mut egui::Ui) {
        let th = self.th;
        // --- 更新 ---------------------------------------------------------------
        let frame_rect = ui.max_rect();
        let (placed, grect) = widgets::group(ui, th, tr("更新", "Update"), |ui| {
            let mut placed = Vec::new();
            ui.horizontal(|ui| {
                widgets::head(ui, th, &trf!("いまのバージョン: {APP_NAME} {APP_VER}{}", "Current version: {APP_NAME} {APP_VER}{}", crate::prerelease_suffix()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let b = ui.add_enabled(self.update_can_apply && !self.busy, egui::Button::new(tr("更新する", "Update")));
                    if b.clicked() {
                        self.request(Action::ApplyUpdate);
                    }
                    placed.push(("更新する".to_string(), b.rect));
                    let b = ui.button(tr("更新を確認", "Check for updates"));
                    if b.clicked() {
                        self.request(Action::CheckUpdate);
                    }
                    placed.push(("更新を確認".to_string(), b.rect));
                });
            });
            if !self.update_msg.is_empty() {
                widgets::muted(ui, th, &self.update_msg);
            }
            let c = ui.checkbox(&mut self.s.update_auto, tr("起動したときに確認する（GitHub に問い合わせます）", "Check at startup (queries GitHub)"));
            if c.changed() {
                self.save_settings();
            }
            placed.push(("起動したときに確認する".to_string(), c.rect));
            placed
        });
        let _ = frame_rect;
        for (name, rect) in placed {
            self.placed.push(Placed { name, rect, frame: grect });
        }
        ui.add_space(8.0);

        // --- 手引き ---------------------------------------------------------------
        egui::Frame::new().fill(th.panel).inner_margin(egui::Margin { left: 14, right: 14, top: 12, bottom: 12 }).show(ui, |ui| {
            let area = egui::ScrollArea::vertical().id_salt("help").auto_shrink([false, false]);
            widgets::scroll(ui, th, area, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 2.0;
                for (tag, text) in help_lines() {
                    match tag {
                        Tag::Head => {
                            ui.add_space(10.0);
                            ui.label(RichText::new(text).font(fonts::bold(pt(12.0))).color(th.accent));
                            ui.add_space(4.0);
                        }
                        Tag::Bold => {
                            // 太字の行は置き場所のパスだけ(「\」が「¥」に見えないよう、英字は Segoe UI)
                            let f = if text.contains('\\') { fonts::path(pt(10.0)) } else { fonts::bold(pt(10.0)) };
                            ui.label(RichText::new(text).font(f).color(th.ink));
                        }
                        Tag::Muted => {
                            ui.label(RichText::new(text).color(th.muted));
                        }
                        Tag::Plain => {
                            if text.is_empty() {
                                ui.add_space(pt(10.0) * 0.8);
                            } else {
                                ui.label(RichText::new(text).color(th.ink));
                            }
                        }
                        Tag::Notices => {
                            ui.add_space(4.0);
                            notices_view(ui, th);
                        }
                    }
                }
                ui.hyperlink_to(RichText::new(REPO_URL).color(th.accent), REPO_URL);
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn width(s: &str) -> usize {
        s.chars().map(char_cols).sum()
    }

    #[test]
    fn 折り返しても文は欠けず幅に収まる() {
        for cols in [0, 1, 20, 37, 80, 120] {
            let lines = wrap_lines(THIRD_PARTY_NOTICES, cols);
            // 元の行ごとにつなぐと元に戻る(どこも捨てていない)
            let joined: String = lines.concat();
            let orig: String = THIRD_PARTY_NOTICES.lines().collect();
            assert_eq!(joined, orig, "cols = {cols}");
            for l in &lines {
                assert!(width(l) <= cols.max(20), "cols = {cols}: {l:?}");
            }
        }
    }

    #[test]
    fn 変な入力でも止まる() {
        for t in ["", "\n\n", "あいうえおかきくけこさしすせそたちつてとなにぬねの", &"x".repeat(1000), "a b c d e f g h i j k l m n o p q r s t u v w x y z"] {
            let lines = wrap_lines(t, 20);
            assert_eq!(lines.concat(), t.lines().collect::<String>());
        }
        // 空白で切れるときは空白の後ろで切る
        let lines = wrap_lines("aaaa bbbb cccc dddd eeee ffff", 20);
        assert_eq!(lines, vec!["aaaa bbbb cccc dddd ", "eeee ffff"]);
    }

    #[test]
    fn 手引きは_api_キーの欄を説明する() {
        let text: String = help_lines().into_iter().map(|(_, s)| s + "\n").collect();
        assert!(text.contains("「API キー」の欄"), "欄の説明が無い");
        assert!(text.contains("「元に戻す」で既定のキーに戻ります"));
        // 環境変数に入れて起動し直す、という古い説明は残さない。キーの値も書かない
        assert!(!text.contains("ASTROMETRY_API_KEY"), "環境変数の古い説明が残っている");
        assert!(!text.contains(zahyou_net::nova::DEFAULT_API_KEY), "手引きにキーの値が出た");
    }

    #[test]
    fn 手引きは外へ送るものと止め方を説明する() {
        // 2026-10-16 の決定: 画像は同意を取らずに送ってよい。その代わり、何が送られるかと止め方を書いておく
        let text: String = help_lines().into_iter().map(|(_, s)| s + "\n").collect();
        assert!(text.contains("送る前に確かめることはしません"), "聞かずに送ることが書かれていない");
        assert!(text.contains("検出した星の位置"), "まず星の位置を送ることが書かれていない");
        assert!(text.contains("画像ファイルそのもの"), "画像ファイルを送ることが書かれていない");
        assert!(text.contains("「方法」を「オフラインのみ」にするか、API キーの欄を空に"), "送らない方法が書かれていない");
        // 同じ日の 3 回目の決定: 公開しない指定を付けて送る。それでも第三者に見られうることを書く
        assert!(text.contains("「公開しない」の指定 (publicly_visible = n) を付けて送ります"), "公開しない指定が書かれていない");
        assert!(text.contains("nova.astrometry.net に送ったものは第三者に見られることがあります"), "第三者に見られうることが書かれていない");
        assert!(text.contains("完全には隠れない場合があります"), "公開しない指定でも隠れきらないことが書かれていない");
        // 2026-10-18 に実サイトで確かめた結果(何が隠れて何が見えるか)と、星の位置で解ければ写真は送らないこと
        assert!(text.contains("送ったものの詳細ページには出ません"), "隠れるものが書かれていない");
        assert!(text.contains("API キーの持ち主のアカウント名が出ます"), "見えるものが書かれていない");
        assert!(text.contains("写真そのものは送りません"), "星の位置で解ければ写真を送らないことが書かれていない");
        // 正式版(2026-10-18): v6 からボタンで入れ替えた人が最初に読むので、入れ替えの方法と .bak の扱いを書く
        assert!(text.contains("「更新を確認」→「更新する」で入れ替えられます"), "ボタンでの入れ替えが書かれていない");
        assert!(text.contains("zahyou.exe.bak"), "v6 の .bak の扱いが書かれていない");
    }

    #[test]
    fn beta_版の間だけ更新の扱いを説明する() {
        let text: String = help_lines().into_iter().map(|(_, s)| s + "\n").collect();
        let beta = zahyou_net::update::prerelease_label(APP_VER).is_some();
        // メジャーバージョンをバージョン番号から組み立てて探す(β版を出すときに説明の「v7」を書き直し忘れると失敗する。docs/release-v7.md 2 節)
        let intro = format!("このバージョンは v{} のβ版です。", env!("CARGO_PKG_VERSION_MAJOR"));
        assert_eq!(text.contains(&intro), beta, "β版の説明の有無がバージョン名と合わない ({APP_VER})");
        assert_eq!(crate::prerelease_suffix().is_empty(), !beta);
        // 起動のログの 1 行目も同じ(β版なら「(β版・Rust 版)」)
        let line = crate::ui::app::startup_line("F");
        assert!(line.starts_with(&format!("zahyou {APP_VER} (")) && line.ends_with("Rust 版)   フォント: F"), "{line}");
        assert_eq!(line.contains("β版・Rust 版"), beta, "{line}");
    }

    #[test]
    fn 表示が埋め込まれている() {
        // 生成物の要るところが入っていること(rs/tools/gen_notices.py が作る)
        for key in ["Tycho-2", "ESA/Gaia/DPAC", "Lang, D., Hogg", "SIL OPEN FONT LICENSE Version 1.1", "UBUNTU FONT LICENCE Version 1.0", "`ring`", "GCC"] {
            assert!(THIRD_PARTY_NOTICES.contains(key), "{key} が無い");
        }
    }
}
