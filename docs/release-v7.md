# v7 を配る手順(β版 → 正式版)

2026-10-16 作成、同日に 2026-10-16 の決定(API キーの欄・DirectX 12 を既定・v7 は当面β版)と、2 回目の決定
(画像は同意を取らずに送ってよい・β の Release にも exe 以外を付ける)、3 回目の決定(nova へは公開しない指定を付けて送る)と、
GitHub の Release の扱いを公式の説明で確かめた結果(0.1 節)に合わせて書き直した。2026-10-18 に、正式版 7.0.0 の準備
(8 節の 1・2 と 9 節。バージョン上げ・README とマニュアルの本文・ノートブックの改名・v6 用の古いものの削除)に合わせて直した。
v6 までの手順(`gui/build_exe.ps1` = PyInstaller、`dev/make_notices.py`)を、cargo の release ビルドの exe・
`rs/THIRD-PARTY-NOTICES.md`・SHA256 の作り直しに置き換えたもの(v6 の 2 つの道具は、7.0.0 の準備でリポジトリから消した。9 節)。
ビルドとテストの細かい説明は [../rs/README.md](../rs/README.md)、決定と実測は [rust-port.md](rust-port.md) の 9・10 節
(β版の出し方の元は 10.7 節)。

**v7 は当初、β版(7.0.0-beta.N)を GitHub のプレリリースで出し、1〜2 か月使って安定を確かめてから正式版 7.0.0 を
main に統合してふつうの Release で出す、とした。** 1〜7 節がβ版、8 節が正式版。push・タグ・Release・配布ページの更新は、
どれもユーザーの了承のあとで行う。
**2026-10-18 にユーザーが「回数については目安程度で、動作に問題が無いことが確認できれば、v7 をリリースしたい」とした。**
`native-rs` のバージョンは 7.0.0 に上げ、README・マニュアルを正式版の形にした(8 節の 1・2)。残りは 8 節の冒頭(「2026-10-18 の時点」)。

---

## 0. 決まったことと、残っていること

決まったこと(2026-10-16。rust-port.md 10.1・10.9 節):

| | 決定 | 実装 |
|---|---|---|
| API キー | ［解析］タブの「解析」の枠に欄(伏せ字・「表示」・「元に戻す」)。**既定は元のキー(v6 と同じ)** | gui.json の `api_key` に平文で保存。空なら問い合わせない。環境変数 ASTROMETRY_API_KEY は gui.json に `api_key` が無いときの初めの値だけ。キーの値は文書・ログ・画面の文に書かない |
| 描画 | **DirectX 12 を既定**(主の画面の GPU・小さな塊)。開けなければ OpenGL → ソフトウェア描画(WARP) | 手で選ぶ引数 `--dx12` / `--glow` / `--gpu display\|low\|high\|warp`。想定は「Windows 11 が動く、RAM 8 GB 以上のノート PC」 |
| v6 からの移り方 | **v7 は当面β版。v6 の自動更新の対象にしない** | バージョン 7.0.0-beta.N をプレリリースで出す(v6 の更新係が見る latest に出ない)。β 自身は v7 の新しいβ版と正式版を探す。**→ 2026-10-18 に正式版へ切り替えた(8 節)** |
| 画像を外へ送ること | **同意を取らずに送ってよい**(今の動きのまま。~~v6 と同じ~~ → 送る前に聞かないのは v6 と同じだが、v6 の exe は画像ファイルを送っていなかった。10 節の 2026-10-19 の訂正) | 方法が「自動」か「オンラインのみ」で、キーがあり、ネットにつながっていると、まず検出した星の位置(と画像の大きさ・手がかり)を、それで解けなければ画像ファイルそのもの(ファイル名も)を nova.astrometry.net へ送る。送らない方法(方法を「オフラインのみ」/ API キーの欄を空)と一緒に、README・マニュアル 2.3・［使い方］タブに書いた |
| nova へ送るときの公開の扱い(3 回目) | **公開しない指定 `publicly_visible = "n"` を付ける**(Rust 版と Python 版(ノートブックを含む)の両方)。文書には「nova に送ったものは第三者に見られることがある」と書く | Rust: `zahyou_net::nova::PUBLICLY_VISIBLE`・`private_settings`(星の位置のリストと画像の両方の request-json の先頭に付ける。呼ぶ側が別の値を渡しても `"n"`)。Python: `dev/zahyou_core.py` の `solve_online` の設定(同じく先頭。native-solver の `b878079` で直し、`53e485e` で native-rs に取り込んだ。β1 のアセットから入っている)。テストは偽の nova が受け取った本文と astroquery の記録(`rs/testdata/gen_net.py`)で。README・マニュアル 2.3・［使い方］タブ・rs/README.md に「公開しない指定を付けて送る。ただし第三者に見られることがある」を足した(0.1 節の注意のとおり、`"n"` でも完全には隠れない場合がある) |
| β の Release のアセット | **exe 以外も付ける**(v6 の Release に合わせる) | `zahyou.exe`・`zahyou_v7_beta.ipynb` と `zahyou_engine.py`・`zahyou-manual-v4.pdf`・`LICENSE.txt`・`THIRD-PARTY-NOTICES.md`(rs/ のもの)・`SHA256SUMS.txt`。`rs/tools/make_release_assets.py` がそろえて検査する(6 節)。ノートブックはエンジンを名前で探すので、改名しても動く(確かめた) |
| 超広角の画像(2026-10-18) | **考慮しない**(望遠鏡の用途では当たらない) | インデックス 4115〜4119 の大きな quad で、写真側の code を画素の平面のまま作るために取りこぼす件(index-format.md 8.4・14 の 9。合成のテストでは短辺 33° 以上で解けない)は直さない。README の「対応画角 4′〜2000′」もそのまま |
| 動作環境(2026-10-18) | **RAM 8 GB 以上(推奨 16 GB)**。作者がノート PC(Core i7-1360P・RAM 16 GB・SSD 1 TB)で軽快に動くことを確かめた | README の「動作環境」・マニュアル 3 章に書いた。RAM 8 GB の PC は確かめていない(zahyou が使う分から、足りる見込み) |

残っていること:

| | 何を決めるか | 今の状態 |
|---|---|---|
| 1 | ~~本物の nova へキーで送る道の確かめ~~ | **2026-10-18 に済み**(ユーザーの指示。10 節の「2026-10-18 の追記」)。β2 の exe の `--selftest … --online` で 3 回送り、星の位置だけで 3 回とも解けた(画像は送っていない)。公開しない指定の効き方は実サイトで確かめた |

(以前ここにあった「GitHub の latest とプレリリースの扱いの確かめ」と「nova が API で送った画像を公開するか」は、0.1 節で確かめて
決着した。nova は 3 回目の決定で公開しない指定を付けることになった。「ノートブック版のログの見出しのバージョンの文字」は 2 節の
`NB_VERSION` で直した。)

### 0.1 確かめた事実(2026-10-16。claude-research のセッションが公式の文書とソースを読んだ結果)

調べ物は作者の手元のノート `claude-research\notes\zahyou-v7-release-facts-20261016.md`(リポジトリの外)。**文書とソースを読んだだけ**で、
Release を作って試したり、nova へ送ったりはしていない。ソースは main / trunk のもので、稼働中のサイトが同じバージョンかは確かめていない。

**GitHub の Release**(以前は記憶による前提だったもの):

| 事実 | 出典 |
|---|---|
| REST API の `GET /repos/{owner}/{repo}/releases/latest` は、**プレリリースでも下書きでもない最も新しい Release** を返す → β をプレリリースで出しても、`releases/latest` を見る v6 の「更新を確認」には届かない | [REST API: releases](https://docs.github.com/en/rest/releases/releases)(Get the latest release) |
| **プレリリースと下書きは latest にできない**(`make_latest` の説明に明記) | 同上(Create / Update a release の `make_latest`) |
| **新しく公開する Release の `make_latest` は既定で `true`** → 正式版(ふつうの Release)は、何も指定しなければ latest になる。値は `true` / `false` / `legacy`(作成日とバージョンで決める) | 同上・[Changelog 2022-10-21](https://github.blog/changelog/2022-10-21-explicitly-set-the-latest-release/) |
| ただし Docs の画面の説明は「Set as latest release を選ばなければセマンティックバージョニングで自動」と書いていて、API の既定 `true` と書き方が食い違う(docs の issue でも指摘)→ **正式版では `--latest` を明示する** | [Managing releases in a repository](https://docs.github.com/en/repositories/releasing-projects-on-github/managing-releases-in-a-repository)・[github/docs#23508](https://github.com/github/docs/issues/23508) |
| `gh release create` は **`--prerelease` と `--latest=false` を一緒に付けられる**(gh に両者の排他の検査は無い)。`--latest` / `--latest=false` を付けたときだけ `make_latest` を送り、付けなければ API の既定に従う。`prerelease` は毎回送る | [gh manual: gh release create](https://cli.github.com/manual/gh_release_create)・[gh のソース create.go](https://github.com/cli/cli/blob/trunk/pkg/cmd/release/create/create.go) |
| (未確認)プレリリースを後から正式版に変えたとき(`gh release edit --prerelease=false`)に latest になるかは、文書に明記が無い → そうするときも `--latest` / `--latest=false` を明示する | — |

→ β は `--prerelease --latest=false`(`--latest=false` は無くても latest にはならないが、意図を明示するため重ねる。7 節)、
正式版は `--latest`(8 節)、正式版のあとの v6 の修正バージョンは `--latest=false`(8 節の 6)。

**nova.astrometry.net の公開の扱い**(3 回目の決定の根拠):

| 事実 | 出典 |
|---|---|
| **`publicly_visible` を付けずに送ると公開(`'y'`)になる**。画像でも星の位置のリストでも同じ受付処理。値は `"y"` / `"n"`。`allow_commercial_use`・`allow_modifications` の既定は `'d'`(API キーの持ち主のプロフィールの既定ライセンス → サイトの既定) | [API 文書](https://astrometry.net/doc/net/api.html)・サーバーの [net/api.py](https://github.com/dstndstn/astrometry.net/blob/main/net/api.py)・[net/abstract_models.py](https://github.com/dstndstn/astrometry.net/blob/main/net/abstract_models.py)・[net/models.py](https://github.com/dstndstn/astrometry.net/blob/main/net/models.py) |
| 公開だと、画像のページ(`/user_images/<id>`)が誰でも見られ、トップの「Recently Submitted Images」・Explore・利用者ごとの一覧・タグや天域の検索に、**API キーの持ち主のアカウント名で**載る | [net/views/image.py](https://github.com/dstndstn/astrometry.net/blob/main/net/views/image.py)・[nova のトップ](https://nova.astrometry.net/) |
| `publicly_visible` は提出の属性として保存されるだけで、**解く処理の条件には使われない**(`"n"` にしても解き方は変わらない) | net/api.py |
| **注意(サーバーのコードの読み。2026-10-18 に実サイトでおおむね確かめた。10 節)**: `"n"` にすると画像の詳細ページは本人以外に見えなくなるが、「最近」「全件」「利用者ごと」「検索」の一覧は公開の印で絞られておらず、画像ファイル・サムネイルの配信と API の `/api/jobs/<id>/…` も公開の印や持ち主を確かめていない → `"n"` は「完全な非公開」ではなく「詳細ページを隠す」程度の可能性がある。だから利用者には「送ったものは第三者に見られることがある」と書く | net/models.py・net/views/image.py・[一覧のテンプレート](https://github.com/dstndstn/astrometry.net/blob/main/net/templates/user_image/image_set.html) |
| astroquery の `AstrometryNet` は、渡された設定だけを送り、`publicly_visible` の既定値を自分では付けない(v6 も付けていなかった = サーバーの既定どおり公開として受け付けられていたはず。実サイトでは確かめていない) | [astroquery の文書](https://astroquery.readthedocs.io/en/latest/astrometry_net/astrometry_net.html)・[core.py](https://github.com/astropy/astroquery/blob/main/astroquery/astrometry_net/core.py) |

## 1. v6 の利用者がどうなるか

- v6 の exe の「更新を確認」(起動時にも既定で確かめる)は、`https://api.github.com/repos/Akashi3060/zahyou/releases/latest` の
  アセット **`zahyou.exe`** の digest(SHA256)を手元の exe と比較し、<strong>違えば「新しい版があります」</strong>と出す。バージョン名は見ない。
- **β版をプレリリースで出している間は、latest は v6 のまま**なので、v6 の利用者には何も出ない(GitHub の API はプレリリースを latest として
  返さず、プレリリースは latest にできない。0.1 節。出したあとに 7 節の 6 (a)・(b) で確かめる)。
- **v7 の正式版を Latest で出した時点で、v6 の全員に「新しい版があります」が出る**(新しく公開する正式の Release は既定で latest になる。
  8 節では `--latest` を明示する)。「更新する」で v7 へ入れ替わり、
  v6 の exe が `zahyou.exe.bak`(102 MB)として残る(v7 が消すのは `.old` だけ)。README とマニュアル 9.1 にそう書いた。
- β の利用者が v6 に戻すときは v6 の zahyou.exe を上書きするだけ。設定はそのまま読める(方法は v6 の文言で書く。10.5 節)。
  API キーの欄の値は v6 では使わず、v6 で保存すると消える(次に v7 を開くと既定のキー)。

## 2. バージョンを上げる

**バージョン名は v7・v8 のような整数の形**にする(2026-10-24 のユーザーの決定。GitHub のタグ名 v2〜v7 と同じ形)。
バージョンを上げるときはメジャーバージョンを 1 つ上げる(7 → 8)。小さな直しでも、配るなら次の整数にする。

- バージョンは **`rs/Cargo.toml` の `[workspace.package] version` の 1 か所**で決まる(10.4 節)。cargo の決まりで数 3 つの形なので、`8.0.0` のように書く。
- 画面に出すバージョン名は、そのバージョンに `v` を付けて末尾の 0 の部分を省いたもの。8.0.0 → `v8`、8.0.0-beta.1 → `v8-beta.1`。
  作るのは `rs/app/build.rs` の `version_label` で、`APP_VER`(ウィンドウのタイトル・ログ・［使い方］・更新の確認)と exe の ProductVersion が使う。
- 7.0.0 までは「`v` + バージョン」の `v7.0.0` だった。配っている v7 の exe のタイトルは `zahyou v7.0.0` のまま。
- exe のバージョン情報は次のとおり付いて変わる(8.0.0 のとき)。プレリリースなら VS_FF_PRERELEASE も付く。

| バージョン情報 | 中身 |
|---|---|
| FileVersion | `8.0.0`(Cargo のバージョンのまま) |
| ProductVersion | `v8`(バージョン名) |
| 数のバージョン | 8.0.0.0 |

- 更新の確認(`zahyou_net::update::parse_version`)は、足りない部分を 0 として読む。そのため `v8` とタグ `v8` と `8.0.0` は同じバージョンとして比べる。
  配っている v7.0.0 の exe も、タグ `v8` を 8.0.0 と読んで新しいバージョンとして案内する。
- `-beta.N` などのプレリリースのバージョンは、タイトル・起動のログ・［使い方］に「(β版)」が付く。
- β版のタグと Release のタイトルもバージョン名の形にする(`v8-beta.N`、タイトルは「zahyou v8-beta.N (β版)」)。7 節の `v7.0.0-beta.N` は v7 のときの書き方。

ただしバージョンの文字は exe の外にも書いてある。**バージョンを上げるときに直す場所は全部で次の 12 個**(11 はβ版のときだけ。上から順に):

| | 直す場所 | 直し方 | 直し忘れたら |
|---|---|---|---|
| 1 | `rs/Cargo.toml` の `[workspace.package] version` | 手で(正式版は `8.0.0`、β版は `8.0.0-beta.N`) | (元) |
| 2 | `rs/Cargo.lock`(ワークスペースの 7 つの crate のバージョン) | `cargo check --workspace` などで cargo が書き換える(手で直さない)。4 節の `--locked` より前に済ませる | 4 節の `cargo build --locked` が止まる |
| 3 | 直下のノートブックの名前 `zahyou_v<大きな版>.ipynb` | `git mv zahyou_v7.ipynb zahyou_v8.ipynb`。`dev/build_nb.py` と `make_release_assets.py` は名前を Cargo のバージョンから決める | テスト `version_in_docs_matches_cargo`(直下に無いと落ちる)・`test_make_release_assets.py`・6 節の notebook の検査 |
| 4 | `dev/nb_main.py` の `NB_VERSION`(ノートブック版のログの見出し) | バージョン名(`"v8"`)→ `python dev/build_nb.py`(直下の `zahyou_engine.py` を作り直す) | テスト `version_in_docs_matches_cargo` と 6 節の notebook の検査 |
| 5 | `rs/THIRD-PARTY-NOTICES.md`(MIT の範囲の一覧にノートブックの名前が入る。exe に埋め込まれる) | 3 節の `python rs/tools/gen_notices.py`(名前は Cargo のバージョンから入る)。作り直したら exe もそのあとでビルドする | 3 節の `gen_notices.py --check` と 6 節の notices の検査 |
| 6 | `dev/make_manual.py` のバージョンの文字(冒頭の説明・表紙の表の「バージョン」の行・9.1 の「ウィンドウのタイトル」)と、ノートブックの名前(4.3・4.5・9.1・付録 B) | 手で | テストでは分からない(β のバージョンの文字だけはテストが拾う)。下の grep で探す |
| 7 | `README.md` と英語版の `README.en.md` のバージョンの文字(「起動と大きさ」の表の見出し・入れ替えの節の「ウィンドウのタイトル」・冒頭の HTML コメント)とノートブックの名前 | 手で。exe の大きさと起動の時間は 4 節でビルドした exe の実測に。**比較の表(ほかのソルバーとの比較)の行は、そのバージョンで測り直したときだけバージョンを上げる**(測り直さないなら、測ったバージョンのまま残す) | 同上 |
| 8 | `docs/img/app-help.png`(［使い方］の「いまのバージョン」が写る) | 4 節でビルドした exe で `python rs/tools/shoot_docs.py --exe … --only app-help`(5 節) | テストでは分からない。撮ったものを目で見る |
| 9 | マニュアル PDF(`…マニュアルv4.pdf`。6 の文字と 8 の写真を貼っている) | 6 と 8 のあとで `python dev/make_manual.py`(5 節) | 6 節の manual の検査(作り直したものとバイト単位で比べる) |
| 10 | `dev/README.md` のノートブックの名前 | 手で | テストでは分からない。下の grep で探す |
| 11 | β版を出すときだけ: `rs/app/src/ui/help_tab.rs` のβ版の説明 3 行(「このバージョンは v7 のβ版です…」。前のメジャーバージョンへの戻し方を含む) | 手で書き直す | テスト `beta_版の間だけ更新の扱いを説明する`(メジャーバージョンをバージョンから組み立てて探すので、書き直し忘れると落ちる) |
| 12 | ノートブック版の拡張モジュール: `rs/py/Cargo.toml` の `[package] version`(exe と同じ形。workspace の外なので受け継げない)・`rs/py/Cargo.lock`・`rs/py/THIRD-PARTY-NOTICES.md`(ノートブックの名前が入る) | version は手で → `cd rs/py && cargo check`(Cargo.lock を書き換える。`CARGO_TARGET_DIR` は一時のフォルダーへ)→ `python rs/tools/gen_notices.py --wheel`。セル A の pip の行の Release の名前(`expanded_assets/v8`)は 4 の `build_nb.py` がバージョンから入れる | テスト `version_in_docs_matches_cargo`、`test_tools.py` の `test_wheel_notices_up_to_date`、6 節の wheels の検査 |

- テスト `version_in_docs_matches_cargo`(`rs/app/src/pipeline.rs`)が見るのは次の 3 つ。
  - README(英語版の `README.en.md` も)・`dev/make_manual.py`・`dev/nb_main.py`・`zahyou_engine.py` の「数.数.数-beta.数」は `Cargo.toml` のバージョンと、バージョン名の形「v数-beta.数」はバージョン名と比較し、違うものがあれば落ちる。
  - `NB_VERSION` がバージョン名と同じか。
  - 直下の `zahyou_v<数>.ipynb` が、今のバージョンの `zahyou_v<大きな版>.ipynb` の 1 つだけか(改名を忘れて `build_nb.py` を走らせると、`build_nb.py` が止める)。
- 正式版どうしのバージョン上げ(7 → 8)で、README とマニュアルに前のバージョンの文字が残っていても、このテストでは分からない。次の grep で探す(GNU grep。表のセルに書くと `|` の扱いで壊れるので、ここに書く)。
  前のバージョンの文字が「配っている前のバージョンの exe の題」のような事実として正しい所もあるので、テストでは一律に落とさない。

```bash
LC_ALL=C.UTF-8 grep -nE 'v7([^0-9]|$)|zahyou_v7' README.md README.en.md dev/make_manual.py dev/make_manual_en.py dev/README.md   # 前の大きな版が 7 のとき
```

- テストにバージョンの文字は書かない(2026-10-17 から)。`version_text` のテストは、バージョン名が次のとおりであることを、バージョンによらず見る。
  - 画面のバージョン名・ログの見出しが、cargo が分けた大・中・小・プレリリースから組み立てたバージョン名(`expected_label`。build.rs と同じ決まり)と同じ
  - 更新の確認の読み方(`parse_version`)で同じ数になる
- `docs/release-v7.md`(この文書の 10 節の記録)と `docs/rust-port.md` のバージョンの文字は、その時の記録なので直さない。
- 解析ログの見出しのバージョン名は、Python の基準値と比べるときに伏せてある(10.4 節)ので、バージョンを上げても `run_solver_vs_python` は落ちない。
- バージョンを上げた exe を Release より前に動かしても、更新の確認は古いバージョンを勧めない(正式版は latest が今より古ければ「最新版です」。10.4 節)。

## 3. 同梱物の表示(先に作る。exe に埋め込まれる)

`rs/THIRD-PARTY-NOTICES.md` は `include_str!` で **exe に埋め込まれる**(［使い方］タブの「同梱しているソフトウェアの表示」)。
表示を作り直したら exe もビルドし直す。**表示 → exe の順**にする。

```bash
export PATH=/c/msys64/ucrt64/bin:$PATH
cd rs
python tools/check_licenses.py           # 依存のライセンスが許可リストの中か(GPL・LGPL・MPL などは失敗)
python tools/gen_notices.py --check      # 古ければ終了コード 1
python tools/gen_notices.py              # 古ければ作り直す(Cargo.lock・Rust・gcc の版が変わったとき)
python -B tools/test_tools.py
python tools/check_licenses.py --wheel   # ノートブック版の拡張モジュール(rs/py)の依存も同じく
python tools/gen_notices.py --wheel      # その表示(rs/py/THIRD-PARTY-NOTICES.md。wheel に入る)
```

- 依存を足したら、必ず `check_licenses.py` を通す(v6 では `crc32c`(LGPL)が連鎖で入っていた)。
- **道具のバージョンは変わることがある**: 作者の PC は MSYS2 を毎日 `pacman -Syu` で上げる(pc-update-watch)。前の Release から `rustc -V`・`gcc -dumpversion` が
  変わっていたら、ビルドする前に `cargo clippy --workspace --all-targets -- -D warnings` と 4 節のテストも通し、上の表示を作り直す
  (2026-11-07 に Rust 1.94 → 1.99.1・gcc 15.2 → 16.2 で、clippy が 54 か所と、`gen_notices.py` が gcc の表示のファイルの置き場所で止まった。10 節)。
  MSYS2 は一部だけ古いバージョンに留められない(rust を戻すと LLVM・gcc の実行時ライブラリも戻すことになる)ので、バージョンは固定せず今のバージョンに合わせる。
- 配る `THIRD-PARTY-NOTICES.md` は **`rs/THIRD-PARTY-NOTICES.md`**(リポジトリ直下にあった試作の Python の exe 用のものは、
  7.0.0 の準備で消した。`gen_notices.py` は以前それとインデックスファイルの条件の文を突き合わせていたが、それもやめた)。

## 4. exe をビルドして確かめる

```bash
export PATH=/c/msys64/ucrt64/bin:$PATH
cd rs
export CARGO_TARGET_DIR=$(pwd)/target-release      # ほかのビルドと分ける(.gitignore の /target-*/)
# 作者のホームのパスを exe に残さない(下の 4.1 節): 依存のソース(CARGO_HOME)を /cargo、rs/ を /zahyou と書き換えて建てる。
# 区切りは \x1f(CARGO_ENCODED_RUSTFLAGS の決まり。パスに空白があっても切れない)。RUSTFLAGS より優先される
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$(cygpath -w "${CARGO_HOME:-$USERPROFILE/.cargo}")=/cargo"$'\x1f'"--remap-path-prefix=$(cygpath -w "$(pwd)")=/zahyou"
cargo clean --release -p zahyou                    # 埋め込みの表示と版情報を確実に入れ直す
cargo build --release -p zahyou --locked           # lto fat なので 2〜3 分(フラグを付けた初回は依存も全部建てる)
EXE=$CARGO_TARGET_DIR/release/zahyou.exe
ls -l "$EXE"; sha256sum "$EXE"
rustc -vV; cargo -V; gcc --version | head -1      # Release 本文に書く(作った道具の版)
```

exe に作者のホームのパスが残っていないかを数える(0 か所でなければ、上の `CARGO_ENCODED_RUSTFLAGS` を付けずにビルドしている。
6 節の `make_release_assets.py` も paths の検査で止める):

```bash
python -B - "$(cygpath -w "$EXE")" <<'EOF'
import sys
sys.path.insert(0, "tools")
import make_release_assets as m
d = open(sys.argv[1], "rb").read()
for h in m.home_dirs():
    print(h, m.count_home_paths(d, h))          # {'UTF-8': 0, 'UTF-16': 0} なら合格
print("/cargo:", d.count(b"/cargo\\registry\\src\\"), "/zahyou:", d.count(b"/zahyou\\"))   # 置き換えた形(β2 の準備で 501 と 2)
EOF
```

テスト(全部で 17 分ほど。外への問い合わせを避けるなら `ZAHYOU_OFFLINE_TESTS=1` と `--skip live`):

```bash
cargo test --workspace -- --include-ignored
cargo clippy --workspace --all-targets -- -D warnings
```

exe そのものを確かめる。**利用者の `%LOCALAPPDATA%\zahyou` に触れないよう、3 つとも一時へ向ける**(`--selftest` は 2026-10-17 から自分で gui.json と cache.json を一時へ向けるが、`--first-frame` は gui.json だけ、`--engine-check`・`--update-check` と手で開く画面は向けない):

```bash
T=$(mktemp -d)
export ZAHYOU_CACHE="$(cygpath -w $T/cache.json)" ZAHYOU_SETTINGS="$(cygpath -w $T/gui.json)" LOCALAPPDATA="$(cygpath -w $T)"
IMG="$USERPROFILE\\Downloads\\Capture_00001 00_10_33.fits"
"$EXE" --engine-check --out "$(cygpath -w $T/engine.txt)"; cat $T/engine.txt
"$EXE" --selftest "$IMG" --offline --out "$(cygpath -w $T/selftest.txt)"; echo rc=$?; tail -30 $T/selftest.txt   # 25/25 で rc=0
"$EXE" --first-frame "$(cygpath -w $T/ff.txt)"; cat $T/ff.txt          # 最初の描画までの時間・書体・renderer=(開いた描き方と GPU)
"$EXE" --update-check --out "$(cygpath -w $T/upd.txt)"; cat $T/upd.txt # GitHub の Releases の一覧を読むだけ
```

- 期待値: `--selftest --offline` が **25/25**(空の cache.json で 1.594′・0.916′ 東・1.304′ 北・1.4610″/px。10.6 節)。
  exe のプロパティでファイル バージョン `7.0.0-beta.N`。`--update-check` は、まだ出していないバージョンなら「最新版です (v7.0.0-beta.N)」。
  正式版(`7.0.0`)なら、ファイル バージョン `7.0.0`(プレリリースのフラグなし)、`--update-check` は Release の前なら
  「最新版です (v7.0.0)。公開されている最新版 v6 より新しいバージョンを使っています。」(latest が今より古いバージョンなら誘わない)。
- 手でも 1 回起動して、［解析］で基準の画像を解き、［準備］の表が「オフライン解析できます」、タイトル・［使い方］に `v7.0.0-beta.N (β版)`
  (正式版なら `v7.0.0`。「(β版)」は付かない)、
  ログの 2 行目に「描画: DirectX 12 / …」が出ることを見る(上の 3 つの環境変数を設定したシェルから起動する)。
  **このとき方法が「自動」でネットがあると、既定のキーで nova へ星の位置を送る**。送りたくなければ、一時の gui.json に
  `{"api_key": ""}` か `{"solve": "オフラインのみ"}` を書いてから起動する。

### 4.1 作者のパスを exe に残さない(`--remap-path-prefix`。2026-10-17、β2 から)

公開した v7.0.0-beta.1 の exe には、作者のホームのパス(`C:\Users\<名前>`)が 504 か所入っていた(公開したアセットは差し替えない。7 節の 3)。

| どこから | 数 | 今の形 |
|---|---|---|
| 依存のクレートのパニック位置情報。cargo は依存のソースを CARGO_HOME の下の絶対パス(`…\.cargo\registry\src\index.crates.io-…\<クレート>-<版>\src\…`)で rustc に渡す | 501 | `/cargo\registry\src\index.crates.io-…\tiff-0.11.3\src\…` |
| ビルドスクリプトが OUT_DIR に作って `include!` するもの(glutin_egl_sys・glutin_wgl_sys の bindings。CARGO_TARGET_DIR の下) | 2 | `/zahyou\target-release\release\build\glutin_egl_sys-…\out/egl_bindings.rs` |
| `--bench` の既定の実写の画像(`selftest.rs` の定数) | 1 | 定数をやめ、`$ZAHYOU_TEST_IMAGES`(無ければ USERPROFILE)の `Downloads\Capture_00001 00_10_33.fits` を実行時に組み立てる(`selftest::bench_real()`。テストの画像と同じ決まり) |

- ワークスペースのソースは cargo が相対パス(`app\src\main.rs`)で渡すので、もともと名前は入らない(置き換えにも当たらない)。
  `strip = true` は記号とデバッグ情報を消すが、パニックの位置情報(ファイル名・行・列)は文字列のデータなので残る。ログの「場所: …」
  (ui/worker.rs の panic のフック)に出るのはこれ。置き換えたあともクレート名・バージョン・ファイル・行は読めるので、問い合わせの役には立つ。
- rs/ は `\` の形(`cygpath -w`)で渡したが、MSYS が `C:/Users/…` の形に直した CARGO_TARGET_DIR の下のパスも置き換わった(rustc は前方一致を
  パスの部品ごとに比較し、`\` と `/` を区別しない)。置き換えたあとの区切りは `/` と `\` が混ざるが、害はない。
- 残る作者の名前は、MIT の著作権の行(埋め込んだ同梱物の表示)とバージョン情報の LegalCopyright の `Yoshitaka Fujikawa` だけで、これは意図したもの。

**手順書の環境変数で渡す理由**(`rs/.cargo/config.toml` に固定値を書かない):

1. パスは PC と作業フォルダーごとに違う(CARGO_HOME、ワークツリー `zahyou` と `zahyou-rs`、ほかの人の PC)。固定値は書いた 1 か所でしか効かず、
   ほかの場所では黙って何もしない。しかも作者のホームのパスをリポジトリに書くことになる。環境変数なら、その場のパスから作れる。
2. `config.toml` の rustflags は rs/ の中の全部のビルド(テスト・clippy・rust-analyzer・ほかのセッションの `rs/target`)に効き、入れた途端に
   それらも依存からビルドし直しになる。プロファイルごとの rustflags と、cargo 自身がこの置き換えをする `trim-paths` は、1.94 ではまだ不安定機能
   (`[profile.release] trim-paths = "all"` は「feature `trim-paths` is required」で止まるのを確かめた)。安定したら `trim-paths` に移す。
3. 付け忘れても配らずに済む: 6 節の `make_release_assets.py` の paths の検査が、ホームのパスが残った exe ではアセットを書かない。

**フラグとビルドし直し**(2026-10-17 に cargo 1.94 で確かめた):

- cargo はフラグを指紋と成果物の名前のハッシュに入れる。付けた初回は依存も全部ビルドする(空の `target-check` から release で 2 分 28 秒。
  β1 の記録の 2 分 33 秒とほぼ同じ)。付けたもの・付けないものは並べて残るので、行き来してもビルドし直しを繰り返さない(zahyou-wcs のテストのビルドで、
  付ける → 付けない で 6 つ(zahyou-wcs と依存)をビルドし直し、そのあとの 付ける → 付けない は全部 Fresh)。
- 環境変数はそのシェルでだけ効く。**上のテスト(`cargo test`・`cargo clippy`)を同じシェルで流すと、テストのビルドにも同じ置き換えが付く**
  (`cargo -v` で全部の rustc の呼び出しに 2 つとも付いているのを見た)。ほかのシェルの `rs/target` のビルドには効かない。
- 付けたままでもテストは通る(10 節)。テストはパニック位置の文字列を見ていない。pipeline.rs のテストの `file!()` はワークスペースの相対パスなので、
  置き換えに当たらない。

## 5. 画面写真とマニュアル

```bash
python rs/tools/shoot_docs.py --exe "$(cygpath -w $EXE)"     # docs/img/app-*.png(13 枚)を撮り直す
python dev/make_manual.py                                     # 天体画像解析プログラム「zahyou」導入・運用マニュアルv4.pdf
```

- `shoot_docs.py` は撮るたびに一時の設定・記憶・LOCALAPPDATA を作り、終わったら利用者の cache.json・gui.json の sha256 が
  変わっていないことを確かめる。**解析する撮影は exe の通信を手元で止めて撮る**(つながらないプロキシ `0.0.0.0:9` を
  ALL_PROXY・HTTPS_PROXY・HTTP_PROXY で渡す。撮る前に同じ環境の `--update-check` が外へ出ずに失敗することを確かめ、止まらなければ
  `"api_key": ""` に切り替えて警告する)。API キーの欄は既定のキーの伏せ字のまま写る。［使い方］の 1 枚だけはネットのまま撮る
  (起動時の更新の確認 = GitHub の一覧を読むだけ。止めると「更新を確認できませんでした」と写る)。
- バージョンを上げたら、少なくとも `app-help.png`(「いまのバージョン」)は撮り直す(`--only app-help`)。
- 画面の並びが変わったら、切り抜きの枠(`shoot_docs.py` の NUMBERS など)を、撮ったものを見て直す。
- **ページ数を書く箇所が複数ある**(Release 本文と配布ページの txt に書くなら、PDF を組んでから数える)。2026-10-16 の下書きは 33 ページ。
- `make_manual.py` は作成日時などを固定して組む(ReportLab の invariant)ので、同じ make_manual.py とフォントからは同じバイトの PDF になる。
  6 節の道具は作り直して、リポジトリの PDF と突き合わせる。make_manual.py を直したら、PDF も作り直して一緒に commit する。
- ノートブック版を直したら `python dev/build_nb.py`(直下の `zahyou_engine.py` と `zahyou_v7.ipynb` のセルの中身を作り直す)。
- 撮影に使う画像 `Capture_00001 00_10_33.fits` と、インデックスファイル(既定の `C:\AstrometryData`)は作者の PC にあるもの。

## 6. アセットをそろえて SHA256 を作る(`rs/tools/make_release_assets.py`)

```bash
DIST=$USERPROFILE/zahyou-dist-v8                   # リポジトリの外。空か無いフォルダー(版名で。β版なら zahyou-dist-v8-beta.N)
# ノートブック版の拡張モジュールの wheel 4 つ(GitHub Actions で建てる。rs/py/README.md)
gh workflow run wheels.yml --repo Akashi3060/zahyou --ref main      # 出す commit が main にある状態で
gh run list --repo Akashi3060/zahyou --workflow wheels.yml --limit 1  # 終わったら ID を見る
WHEELS=$USERPROFILE/zahyou-wheels-v8                                 # リポジトリの外。空のフォルダー
gh run download <ID> --repo Akashi3060/zahyou -n zahyou-native-wheels -D "$WHEELS"
python rs/tools/make_release_assets.py --exe "$(cygpath -w $EXE)" --wheels "$(cygpath -w $WHEELS)" --out "$(cygpath -w $DIST)"
(cd "$DIST" && sha256sum -c SHA256SUMS.txt)
```

そろえるもの(v6 の Release に合わせる。名前はバージョンから決まる):

| アセットの名前 | 元 | 中身の検査 |
|---|---|---|
| `zahyou.exe` | 4 節の `$EXE`(**名前は必ず `zahyou.exe`**。更新の確認はこの名前で探す) | バージョン情報(FileVersion・ProductVersion・数のバージョン・プレリリースのフラグ)と `--engine-check` の version= が `rs/Cargo.toml` のバージョンと同じ(FileVersion はバージョンのまま、ProductVersion と version= はバージョン名。2 節)。**ビルドした人のホームのパス(USERPROFILE)が 0 か所**(paths。区切り `\` `/`・MSYS の `/c/…`・大文字小文字・UTF-8 と UTF-16 のどれでも数える。4.1 節) |
| `zahyou_v<大きな版>.ipynb`(β版なら `zahyou_v8_beta.ipynb` の形) | リポジトリ直下の同じ名前のノートブック(バージョンを上げたら改名する。2 節の 3。v7 は 2026-10-18 に `zahyou_v6.ipynb` から改名した。配る名前はバージョンから決まる。β版の名前は前のバージョンと紛れないよう) | セルの並びと中身が `dev/build_nb.py` の出力と同じ(出力の例はリポジトリのものを残す) |
| `zahyou_engine.py` | リポジトリ直下 | `dev/build_nb.py` の出力と同じ・`NB_VERSION` がバージョン名(2 節) |
| `zahyou-manual-v4.pdf` | `天体画像解析プログラム「zahyou」導入・運用マニュアルv4.pdf` | `dev/make_manual.py` で作り直したものとバイト単位で同じ |
| `LICENSE.txt` | `LICENSE` | — |
| `THIRD-PARTY-NOTICES.md` | `rs/THIRD-PARTY-NOTICES.md`(exe の［使い方］タブでも読める) | exe に埋め込んだものと同じ・`gen_notices.py --check` で最新 |
| `zahyou_native-<バージョン>-cp39-abi3-<プラットフォーム>.whl` 4 つ | `--wheels`(GitHub Actions の成果物。Windows x86_64・Mac universal2・Linux x86_64・Linux aarch64)。ノートブックのセル A の 2 つ目の pip の行が、この Release のページから探す(2026-11-17 から) | 4 つそろっていてバージョンが Cargo のバージョン(PEP 440 の形。8.0.0-beta.1 → 8.0.0b1)、`.dist-info/licenses/THIRD-PARTY-NOTICES.md` が `rs/py/THIRD-PARTY-NOTICES.md` と同じ、拡張モジュールにホームのパスが無い(手元で建てたものを混ぜない)、`rs/py/Cargo.toml` の版も同じ(wheels) |
| `SHA256SUMS.txt` | 上の全部の SHA256(`sha256sum -c` の形、LF) | 書いたあと読み直して照合 |

- 検査が 1 つでも落ちたら、何も書かずに終了コード 1。`--skip version|paths|notices|manual|notebook|wheels` は試しのとき用(最後に「確かめていない」と出る)。
- paths の検査は、この道具を走らせた PC の USERPROFILE を探す(exe をビルドした PC で走らせる前提)。
- 出力先は、空か無いフォルダーで、リポジトリの外に限る(直下に .gitignore が無いので)。
- テキストファイル(.ipynb・.py・.txt・.md)は改行を LF にそろえて書く(作業ツリーが CRLF でも SHA256 が変わらない。`LICENSE.txt` は
  v6 の Release のものと同じ SHA256 になった)。exe と PDF はそのままコピーする。
- テスト: `python -B rs/tools/test_make_release_assets.py`(release の exe があれば `ZAHYOU_RELEASE_EXE` で渡すとバージョン情報・同梱物の表示・
  ホームのパスが無いことも確かめる。34 本(2026-10-18 に改名のテストを、2026-10-24 にバージョン名とノートブックの元の名前のテストを足した)。4 節の置き換えを付けずにビルドした exe なら、ホームのパスのテストが落ちる)。
- 2026-10-16 に、`7.0.0-beta.1`(help_tab.rs を直したあとの release の exe、14,039,040 バイト)で 4 つの検査が通り、`sha256sum -c` で 6 つとも OK。
  公開しない指定を入れたあと(exe 14,041,088 バイト・マニュアル v4 を作り直したもの)も同じく通った(rust-port.md 10.10)。
  ノートブックのアセット(`zahyou_v7_beta.ipynb`・`zahyou_engine.py`)の公開しない指定は、Python 版の直し(native-solver の `b878079`)を
  `53e485e` で取り込み、`dev/build_nb.py` で作り直してある(β1 のアセットから `solve_online` が `publicly_visible: "n"` を付ける。
  以前ここに「取り込んでからそろえる」と書いていた残りは、これで済んだ)。

SHA256 は Release の本文にも書く(SHA256SUMS.txt を貼る)。正式版では配布ページの `はじめにお読みください.txt` にも書く(8 節)。

## 7. β版を GitHub に出す(rust-port.md 10.7 節。ユーザーの了承のあとで)

1. `native-rs` を push する(**main には統合しない**)。タグは **`v7.0.0-beta.N`**(v + Cargo のバージョン)を、配る exe をビルドした `native-rs` の commit に付ける。
2. Release は **「Set as a pre-release」に印、「Set as the latest release」は付けない**(gh では `--prerelease --latest=false`。0.1 節)。
   下書きで作り、中身を見てから出す:

```bash
# 資産は 6 節でそろえた $DIST の 7 つ(SHA256SUMS.txt も)。本文は $DIST の外に書いておく
gh release create v7.0.0-beta.N --repo Akashi3060/zahyou --target native-rs --prerelease --latest=false --draft \
  --title "zahyou v7.0.0-beta.N (β版)" --notes-file release-notes-v7.0.0-beta.N.md \
  "$DIST/zahyou.exe" "$DIST/zahyou_v7_beta.ipynb" "$DIST/zahyou_engine.py" "$DIST/zahyou-manual-v4.pdf" \
  "$DIST/LICENSE.txt" "$DIST/THIRD-PARTY-NOTICES.md" "$DIST"/zahyou_native-*.whl "$DIST/SHA256SUMS.txt"
# 出す前に確かめる: pre-release にチェックが入っている・Latest でない・下書き・アセットが 11 個で digest が SHA256SUMS.txt と同じ
gh release view v7.0.0-beta.N --repo Akashi3060/zahyou --json isPrerelease,isDraft,assets \
  --jq '"prerelease=\(.isPrerelease) draft=\(.isDraft)", (.assets[]|[.name,.size,.digest]|@tsv)'
gh api repos/Akashi3060/zahyou/releases/latest --jq .tag_name                                # v6 のまま
gh release edit v7.0.0-beta.N --repo Akashi3060/zahyou --draft=false --latest=false         # 出す(--prerelease は付いたまま)
```

   `--latest=false` は無くても latest にはならない(プレリリースは latest にできない)が、意図を明示するため作るときと出すときの両方に付ける
   (gh は `--prerelease` と一緒に受け付ける。0.1 節)。下書きと一緒に `make_latest` を送ったときの API の扱いは確かめていない。
   作るときに断られたら、作るときの `--latest=false` を外し、出すとき(`gh release edit`)だけに付ける。
3. **公開したβのアセットは差し替えない**。直したら N を上げて新しい Release にする(βの更新の確認は「今より新しいバージョン」しか出さないので、
   同じタグのビルドし直しはβの利用者に届かない)。
4. **間違えて正式の Release(pre-release のチェックなし)で出すと、そのまま v6 の全員に入れ替えが出る**。チェックを入れ忘れたら、すぐ pre-release に直す。
5. Release 本文に書くこと(v6 の本文を土台に): β版であること・v6 の更新には出ないこと・v6 との行き来(1 節)、ダウンロードの警告(5 枚の図。
   exe の中身によらない)、画面の写真(raw の URL は <strong>`…/zahyou/v7.0.0-beta.N/docs/img/…`(タグ)</strong>で書く。`main` には β の写真が無い)、
   v6 からの変更(WSL 不要・Rust・速さと大きさ。数字は README の「実測値」と同じもの)、API キーの欄と、外へ送るもの(まず星の位置、
   解けなければ画像ファイルそのもの。送る前に聞かない。**公開しない指定 `publicly_visible = n` を付けて送るが、nova に送ったものは
   第三者に見られることがある**)と送らない方法(方法を「オフラインのみ」/ API キーの欄を空)、
   付けたアセットの一覧(6 節)と SHA256SUMS.txt の中身、ノートブックの名前(`zahyou_v7_beta.ipynb`。中身はリポジトリの `zahyou_v7.ipynb`)、
   作った道具のバージョン(rustc・gcc)、動作環境(想定は Windows 11・RAM 8 GB 以上のノート PC、確かめた PC は 1 台だけ)、
   描画方式の手動の選び方(`--glow`・`--gpu`)、問い合わせのときに欲しいもの(ログの「描画: …」の行、遅いときは `--bench-ui` の記録)、
   ライセンス(Rust のクレート 213 個、GPL・LGPL・MPL なし)。
6. 出したあとに確かめる(10.7 節の 6):
   - (a) `gh api repos/Akashi3060/zahyou/releases/latest --jq .tag_name` が **`v6` のまま**
   - (b) v6 の exe の「更新を確認」が「最新版です」(v6 の exe を一時の LOCALAPPDATA で起動して)
   - (c) 一つ前のβ版の exe の `--update-check` が「新しいバージョンがあります: v7.0.0-beta.N」(N ≥ 2 のとき)
   - (d) 新しいβ版の exe の `--update-check` が「最新版です (v7.0.0-beta.N / 日付 版)」
   - (e) 作者以外の PC(か、別の Windows のユーザー)で Edge からダウンロードし、README の 5 枚の警告の順に出るか(今の図は v6 の exe のとき)。
     想定のノート PC(Windows 11・RAM 8 GB)で 1 台は起動と解析を確かめ、README の「確かめた PC は 1 台だけ」を書き足す
7. β の間に v6 の修正バージョンを出すときは、ふつうの Release(Latest)でよい(β の利用者はメジャーバージョン 7 しか見ないので影響しない)。
   gh では `--latest` を明示する(0.1 節。既定でも latest になるはずだが、Docs の説明と API の既定の書き方が食い違っているため)。
8. 配布ページ(Nextcloud)には β を置かない(v6 の利用者向けのまま)。置くなら 8 節の手順で、v6 と取り違えない名前にする。

## 8. 正式版(7.0.0)を出す(動作に問題が無いことを確かめてから。2026-10-18 の決定。当初は「1〜2 か月使ってから」)

**2026-10-18 の時点**(ユーザーの指示「回数については目安程度で、動作に問題が無いことが確認できれば、v7 をリリースしたい」。`native-rs` で):

- 済み: バージョンを `7.0.0` に(10-18 時点の 2 節の表の 1〜5 = Cargo.toml・Cargo.lock・NB_VERSION・make_manual.py・README)、README・マニュアルの本文(`dev/make_manual.py`)を正式版の形に(下の 2)、
  ノートブックを `zahyou_v6.ipynb` から `zahyou_v7.ipynb` に改名、v6 用の古いものを消した(9 節)、`rs/THIRD-PARTY-NOTICES.md` を作り直した
  (MIT の範囲の一覧の 1 行。exe に埋め込まれる)。
- 残っていること(この順に):
  1. 4 節で 7.0.0 の exe をビルドし、テストと exe を確かめる(期待値は 4 節の正式版の形)。README の exe の大きさと起動の時間を、その exe の実測に
     (今の数字は β2 の exe のもの。表の見出しだけ `v7.0.0` にしてある)
  2. 5 節: 画面写真を 7.0.0 の exe で撮り直し、`python dev/make_manual.py` でマニュアル PDF を作り直して commit する。
     2026-10-18 の点検で、［解析］の画像欄に作者のホームのパス(`C:\Users\<名前>\Downloads\…`)が写っている写真があると分かったので、
     `app-help.png` だけでなく全部を、名前の入らない場所(`C:\Users\Public\…`)にコピーした基準の画像で撮り直す(`shoot_docs.py --image`)
     (リポジトリの PDF は β2 の本文のまま。作り直すまで 6 節の manual の検査は通らない)
  3. 6 節でアセットをそろえる(ノートブックのアセットは `zahyou_v7.ipynb`)。なお直下の `zahyou_v7.ipynb` に残している出力の例(セル C の見出し)は
     v6 で走らせたときのまま `zahyou v6` と出ている(`build_nb.py` はセルの中身だけを差し替え、出力の例は残す)。差し替えるなら、
     ネットを切るか `SOLVE_MODE = 'OFFLINE'` で走らせ直して保存する(任意)
  4. 下の 3(v6 の Release 本文のリンクの固定。main への統合の前)→ 1 の統合(PR)→ 4 の Release → 5 の確かめ → 配布ページの差し替え(下)

1. `native-rs` を main に統合する(PR。`native-rs` は Python 版の `native-solver` を取り込んでいる)。`rs/Cargo.toml` のバージョンを `7.0.0` にし、
   2〜6 節をやり直す(バージョンを上げると「(β版)」は自然に消える。ノートブックのアセット名は `zahyou_v7.ipynb` になる)。
   → バージョンを `7.0.0` にしたのは 2026-10-18(済み)。統合と 4〜6 節は残り(上)。
2. README を正式版の形にする: β版のタグへのリンク(`releases/tag/v7.0.0-beta.N`)を `releases/latest` に戻し、「いまの v7 はβ版です」と
   「v6 とβ版」の段落、ノートブックの入手先の β の注記を書き換える(README 冒頭の HTML コメントに書いてある)。マニュアルの表紙の「バージョン」の行と
   2.1・9.1・付録 B も同じ。2 節のテスト `version_in_docs_matches_cargo` が、β のバージョンの文字の残りを場所つきで出す。
   → **済み(2026-10-18)**。「いまの v7 はβ版です」は「v6 を使っている方へ」の案内に、「v6 とβ版」は「v6 から入れ替える」
   (v6 の「更新する」で入れ替わる・`zahyou.exe.bak` が残る・設定とインデックスファイルはそのまま・WSL は要らない・β版の利用者には 7.0.0 が出る)に、
   ノートブックのアセット名と入手先(Releases の最新と配布ページ)を v7 に。マニュアルも同じ(表紙・2.1・4.3・4.5・9.1・付録 B)。
3. **v6 の Release 本文のリンクを、v6 の exe をビルドした木に固定する。** v6 の本文のリンクは 13 個で、うち 12 個が `main` を指す
   (`raw.githubusercontent.com/Akashi3060/zahyou/main/docs/img/` の画面写真 3 枚(`app-analyze`・`app-numbers`・`app-prepare`)と
   ダウンロードの警告の図 6 枚、`github.com/Akashi3060/zahyou/blob/main/` の `LICENSE`・`THIRD-PARTY-NOTICES.md`・`gui/README.md`)。
   残りの 1 個は既定のブランチの README の見出し `github.com/Akashi3060/zahyou#動作環境`。main を v7 にすると、v6 の Release ページに
   v7 の画面(WSL の行の無い［準備］タブ)と v7 の文書が出る。さらに 7.0.0 の準備で直下の `THIRD-PARTY-NOTICES.md` と `gui/` を消したので、
   固定しないとこの 2 つのリンクは 404 になる。固定した本文で `gh release edit v6 --notes-file …`。**main への統合の前に**行う。
   - **固定先は `b25a42f74236b2d05bf984993a8b4b44eaf4ee00`**(今の main の先頭。「更新したあと新しい exe が起動しない問題を直した (#23)」、
     2026-09-18)。v6 の配っている exe をビルドした木と同じ木(木のハッシュ `84dacb9d…`)で、リンク先の 12 個が全部ある(2026-10-17 に
     `git cat-file -e b25a42f:<パス>` で確かめた)。URL の `main` を 40 桁の SHA に置き換える
     (`raw.githubusercontent.com/Akashi3060/zahyou/b25a42f74236b2d05bf984993a8b4b44eaf4ee00/docs/img/app-analyze.png`、
     `github.com/Akashi3060/zahyou/blob/b25a42f74236b2d05bf984993a8b4b44eaf4ee00/LICENSE`)。README の見出しは
     `github.com/Akashi3060/zahyou/blob/b25a42f74236b2d05bf984993a8b4b44eaf4ee00/README.md#動作環境`(b25a42f の README に `# 動作環境` がある)。
     読める名前にしたければ、b25a42f に新しいタグ(例 `v6-docs`)を付けて push し、SHA の代わりに使う(タグもユーザーの了承のあとで)。
   - **タグ `v6`(= `ecf7618`、2026-08-31)には固定しない。** その木には `docs/`・`gui/`・`LICENSE`・`THIRD-PARTY-NOTICES.md` が無く、
     `main` を `v6` に置き換えると 12 個が全部 404 になる(以前のこの節は「`main` を `v6` に置き換える」と書いていたが、成り立たない)。
     `v6` はブランチ(`fecece4`)とタグの両方にある名前でもあり、`git` でも「ambiguous」と言われる。
   - **`3936e02` も使わない。** v6 の exe をビルドした PR #23 の commit そのもの(木は b25a42f と同じ)だが、main には squash で `b25a42f` として入り、
     `3936e02` はどのブランチ・タグからもたどれない。GitHub 側でいつまで引けるか分からない。
   - 書き換えたら、本文のリンクを 13 個とも開いて 200 になることを確かめてから出す。
   **統合(PR の merge)から Release までは間を置かない。** 統合すると main の README が「Releases の最新(v7)からダウンロードする」になるのに、
   Release を出すまで latest は v6 のままで、食い違うため。アセット・本文・確かめ(5 節まで)は統合の前に全部そろえておく。
   正式版の Release 本文に書くこと(β版の 7 節の 5 とは逆の内容になる): v7 になって何が変わったか(WSL が要らない・Rust・速さと大きさ)、
   **v6 からの入れ替え**(v6 の［使い方］の「更新を確認」→「更新する」で入れ替わる・`zahyou.exe.bak` が残るので動いたら消してよい・
   設定と覚えた座標とインデックスファイルはそのまま・WSL の astrometry.net は要らなくなる・v6 への戻し方)、β版の利用者には β版の「更新を確認」で
   7.0.0 が出ること、ダウンロードの警告(5 枚の図)、画面の写真(raw の URL はタグ `v7` で書く)、API キーの欄と外へ送るもの
   (2026-10-18 に実サイトで確かめた、第三者から何が見えて何が隠れるか)、アセットの一覧と SHA256SUMS.txt、ノートブックの名前 `zahyou_v7.ipynb`、
   動作環境(RAM 8 GB 以上・推奨 16 GB、確かめた PC 2 台)、作った道具のバージョン、ライセンス(クレート 213 個、GPL・LGPL・MPL なし)。
4. タグ **`v7`**(main の統合したあとの commit。v5・v6 と同じ付け方。exe のバージョンは `7.0.0` のまま。2026-10-19 のユーザーの指示で
   `v7.0.0` から付け替えた)で **ふつうの Release(Latest)**。ここで v6 の全員と β の利用者に入れ替えが出る(1 節)。
   新しく公開する正式の Release は API の既定で latest になるが、Docs の画面の説明と書き方が食い違っている(0.1 節)ので、**`--latest` を明示する**。
   β と同じく下書きで作って中身を見てから出す(アセットは 6 節。ノートブックは `zahyou_v7.ipynb`)。下書きは latest にできないので、
   `--latest` は出すとき(`gh release edit`)に付ける:

```bash
gh release create v7 --repo Akashi3060/zahyou --verify-tag --draft \
  --title "zahyou v7.0.0" --notes-file release-notes-v7.0.0.md \
  "$DIST/zahyou.exe" "$DIST/zahyou_v7.ipynb" "$DIST/zahyou_engine.py" "$DIST/zahyou-manual-v4.pdf" \
  "$DIST/LICENSE.txt" "$DIST/THIRD-PARTY-NOTICES.md" "$DIST"/zahyou_native-*.whl "$DIST/SHA256SUMS.txt"
gh release view v7 --repo Akashi3060/zahyou --json isPrerelease,isDraft,assets \
  --jq '"prerelease=\(.isPrerelease) draft=\(.isDraft)", (.assets[]|[.name,.size,.digest]|@tsv)'   # prerelease=false
gh release edit v7 --repo Akashi3060/zahyou --draft=false --latest                           # 出す(ここで v6 の全員に入れ替えが出る)
gh api repos/Akashi3060/zahyou/releases/latest --jq .tag_name                                # v7
```

5. 出したあと: `releases/latest` が `v7.0.0`、アセット `zahyou.exe` の digest が 6 節の SHA256、v6 の exe(一時の LOCALAPPDATA)の
   「更新を確認」→「更新する」で v7 が起動し、`zahyou.exe.bak` が残り、v6 で書いた gui.json の設定(方法・目標・配色)が出ること
   (v6 の入れ替えのスクリプトは環境変数を引き継いで v7 を起動するので、v7 も一時の LOCALAPPDATA を使う)。
6. 正式版のあとに v6 の修正バージョンを出すときは `--latest=false`(付けないと、新しく公開する正式の Release は既定で latest になる。0.1 節。
   latest が v6 に戻ると、v6 の利用者向けの意図とずれる。v7 の利用者は latest が古ければ入れ替えに誘わないので守られる)。
7. 戻すとき(v7 に問題があったとき): `gh release edit v6 --latest`。v6 の利用者はそのまま。v7 の利用者は latest が古いバージョンなので
   入れ替えに誘われない(10.4 節)— 戻ってほしいなら案内して手で上書きしてもらう。

### 配布ページ(Nextcloud)を差し替える(正式版のとき。ユーザーの了承のあとで)

公開共有(token `M2sNsnA2K4oJ4Co`)は**閲覧のみ**で、WebDAV の PUT は 403(v6 のころの `dev/upload_share.py` で確かめた。この道具は
7.0.0 の準備で消した)。`R:`(YoFu)からも書けない。
実体は `/mnt/tank/TrueNAS/AstroKIT/10_探究課/1011_掩蔽観測班/外部共有/天体画像解析プログラム_zahyou`(所有者 AstroKIT。2026-11-26 に AstroKIT の
フォルダーを組み直したときに、この場所と名前になった。v9 までは `…/AstroKIT/掩蔽観測班/外部共有フォルダー/天体画像解析プログラム「zahyou」`)。
差し替えの前に、`R:\AstroKIT` の下の今の場所と、公開共有の一覧(public.php/webdav の PROPFIND)が同じ中身かを確かめる。

**差し替えたあとの配布ページに置くもの**(2026-10-18 のユーザーの決定): `zahyou.exe`・`zahyou_v7.ipynb`・`zahyou_engine.py`・
マニュアル v4(`…マニュアルv4.pdf`)・`LICENSE.txt`・`THIRD-PARTY-NOTICES.md`(`rs/` のもの)・`はじめにお読みください.txt`・インデックスファイルの zip
(と、その `SHA256SUMS.txt`)。v6 の `zahyou_v6.ipynb` と `…マニュアルv3.pdf` は置かない(消すのも了承のあとで)。

- **今あるファイルの中身を替える**(`zahyou.exe`・`THIRD-PARTY-NOTICES.md`・`LICENSE.txt`・`zahyou_engine.py`・
  `はじめにお読みください.txt`): TrueNAS の root(一時 cronjob)で **`cat 新しいもの > 今のもの`**。inode が変わらないので、所有者・ACL・
  公開共有の設定はそのまま。作業ファイルは書ける `R:\AstroKIT\` に置き、終わったら root で消す(root が書いたものは `chown YoFu:YoFu` しないと
  Windows から消せない)。手順の型は CLAUDE.md の TrueNAS の節と、メモリの zahyou-release-pipeline。
- 配布ページの名前は Release のアセットと一部違う(マニュアルは配布ページでは `…マニュアルv4.pdf`、アセットは `zahyou-manual-v4.pdf`。中身は同じ)。
  `SHA256SUMS.txt` は配布ページではインデックスファイルの zip 用なので、Release の `SHA256SUMS.txt` で上書きしない。
- **新しい名前のファイル**(`zahyou_v7.ipynb`・`…マニュアルv4.pdf`)は `cat >` では作れない(新しい inode になる)。作ったあと所有者と ACL を
  今あるファイル(例 `…マニュアルv3.pdf`)と同じにしたか、`stat` と ACL の表示で見比べる。そのあとで `zahyou_v6.ipynb` と `…マニュアルv3.pdf` を消す。
- `はじめにお読みください.txt` は v6 の記述が多い。直すところ: 大きさ(102 MB)・起動(4 秒)・誤検知の理由(Python をまとめているため)・
  SHA256・［準備］タブ(WSL・解析エンジン・設定ファイル)・入れ替え(`zahyou.exe.bak`、「WSL は作り直さなくて構いません」、タイトル `zahyou v6`)・
  消すもの(102 MB、WSL の中の解析エンジン)・動作環境の表(WSL2)・マニュアルの名前とページ数(v3・33 ページ)・ライセンス(astrometry.net を
  ［準備］タブが WSL へ入れる)。API キーの欄のことも足す。README の文に合わせる。
- 仕上げに、**公開 URL から実際にダウンロードして SHA256 を照合する**(外部ストレージなので、Nextcloud の一覧が新しい中身を見ているかも同時に確かめられる)。

## 9. 後片付け

- メモリの `zahyou-release-pipeline` を Rust の手順(この文書)に合わせて書き直す(今は PyInstaller の `build_exe.ps1 -Clean -Test` と
  `dev/make_notices.py` が書いてある)。
- β の期間が過ぎて v6 を配らなくなったら、`Solve::stored_label` を `label()` に戻してよい(rust-port.md 10.5 節)。
- ~~`gui/build_exe.ps1`・`gui/zahyou.spec`・`dev/make_notices.py`(PyInstaller の exe 用)を残すか(v6 と試作版の記録として残すなら、
  README の「中身に興味がある方へ」の説明はそのまま)。~~ → **済み(2026-10-18、ユーザーの決定で消した)**。消したのは `gui/` の全部
  (Python の試作の画面・v6 の更新係 `zahyou_update.py`・`zahyou_env.py`・PyInstaller の `build_exe.ps1`・`zahyou.spec`・画面のテスト
  `test_*.py`・`README.md`・`.gitignore`)、`dev/make_notices.py`、`dev/upload_share.py`、直下の `THIRD-PARTY-NOTICES.md`(Python の exe 用)、
  直下の `zahyou.ipynb`(2025-11 の v5 のノートブック)、直下のマニュアル v3 の PDF。どれも commit `0b73d36`(旧タグ v7.0.0-beta.2)の木に残っている
  (`git show 0b73d36:gui/zahyou_update.py` など)。照合値を作る `rs/testdata/gen_net.py` は `gui/` の Python 版を読むので、
  作り直すときはそのタグの木を `ZAHYOU_PY_REPO` に指す(rs/README.md)。

## 10. 出した記録

### v7.0.0-beta.1(2026-10-16 15:58 JST に公開。ユーザーの指示「すべて揃えてからβ版のリリースまで」)

- タグ `v7.0.0-beta.1` = `native-rs` の `8b7060c`(exe をビルドしたのは `42a9d31`。間の 1 つは README の exe の大きさだけで、exe の中身は同じ)。
  Release: <https://github.com/Akashi3060/zahyou/releases/tag/v7.0.0-beta.1>(Pre-release。本文の元は手元の
  `release-notes-v7.0.0-beta.1.md` で、リポジトリには入れていない)
- 道具: rustc 1.94.0 / cargo 1.94.0(MSYS2 UCRT64、`x86_64-pc-windows-gnu`)、gcc 15.2.0。`cargo build --release -p zahyou --locked` 2 分 33 秒
- テスト: `cargo test --workspace -- --include-ignored` **279 本通過・失敗 0**(17 分 19 秒)、clippy 指摘 0、check_licenses・`gen_notices --check`・
  test_tools(15 本)OK、`test_make_release_assets.py` 24 本(release の exe を要る 2 本は飛ばした)。exe の `--selftest --offline` 25/25、
  `--engine-check` の version= v7.0.0-beta.1、`--first-frame` DX12 / RTX 3060。Python の `dev/test_online_settings.py` 14/14
- アセット(6 節の 4 つの検査が全部 OK): `zahyou.exe` 14,041,088 バイト `fc39b8d8…dfceb5`、`zahyou_v7_beta.ipynb` `03839c92…259d`、
  `zahyou_engine.py` `27186b85…8b8e`、`zahyou-manual-v4.pdf`(33 ページ)`d62c2e83…81e2`、`LICENSE.txt` `4efc7bab…a3f8`、
  `THIRD-PARTY-NOTICES.md` `f037a257…bdd4`。GitHub の各アセットの digest は SHA256SUMS.txt と全部同じ
- 出したあと(7 節の 6): (a) latest は `v6` のまま。(b) Release からダウンロードした v6 の exe(`5f771f33…3605`)の `--update-check` は
  「最新版です (v6 / 2026-09-17 版)」。(d) Release からダウンロードしたβの exe(SHA256 は SHA256SUMS.txt と一致)の `--update-check` は
  「最新版です (v7.0.0-beta.1 / 2026-10-16 版)」。どれも ZAHYOU_CACHE・ZAHYOU_SETTINGS・LOCALAPPDATA を一時に向けて動かし、
  利用者の cache.json・gui.json の sha256 は前後で同じ。**(e) 別の PC・想定のノート PC はまだ**(0 節の 1 の本物の nova の確かめも、まだ)
- 分かったこと:
  - `gh release create … --prerelease --latest=false --draft` は断られずに通った(7 節の 2 の「確かめていない」の答え)。
    タグを先に push しておき `--verify-tag` で作った。下書きの間の URL は `releases/tag/untagged-…` になる
  - Git Bash の `python` が MSYS2 UCRT64 の Python 3.14 を指していて、reportlab が無く manual の検査が落ちた(アセットは書かれない)。
    `make_release_assets.py` は Windows の Python 3.13(`%LOCALAPPDATA%\Programs\Python\Python313\python.exe`)で走らせる
  - 画面写真(14:24 に撮影)のあとに［使い方］の手引きの文が増えたが、`app-help.png` に写る範囲(上の 3 節)は変わっていないので撮り直していない
  - (2026-10-17 に見つけた)公開した exe(`fc39b8d8…`)に**作者のホームのパス `C:\Users\<名前>` が 504 か所**入っていた。依存のクレートの
    パニック位置情報が 501、glutin のビルドスクリプトが OUT_DIR に作ったものが 2、`--bench` の既定の画像が 1。アセットは差し替えず(7 節の 3)、
    β2 から消す(4.1 節・下の「β2 の準備」)

### β2 の準備: 作者のパスを exe から消す(2026-10-17。このあと下の v7.0.0-beta.2 で出した)

- 変えたもの: 4 節の `CARGO_ENCODED_RUSTFLAGS`(`--remap-path-prefix` を 2 つ。理由は 4.1 節)、`selftest::bench_real()`(`--bench` の既定の画像を
  実行時に組み立てる)、`make_release_assets.py` の paths の検査とテスト(31 本)。
- 確かめ方: 4 節の手順で `CARGO_TARGET_DIR=rs/target-check`(試しの置き場。.gitignore の `/target-*/`)に release をビルドした(2 分 28 秒。
  `cargo build -v` の rustc の呼び出し 274 回の全部に 2 つとも付いた)。exe のバイト列を Python で数えた結果:

| | β1 の exe(公開したもの) | 置き換えてビルドした exe |
|---|---|---|
| 大きさ | 14,041,088 バイト | 14,033,408 バイト |
| `C:\Users\<名前>` | 502 | **0** |
| `C:/Users/<名前>` | 2 | **0** |
| `<名前>`(作者のユーザー名、小文字のまま) | 504 | **0** |
| `/cargo\registry\src\index.crates.io-…`(依存のパニック位置情報) | 0 | 501 |
| `/zahyou\target-check\release\build\glutin_*_sys-…\out/…`(OUT_DIR) | 0 | 2 |
| ワークスペースの相対パス(`app\src\main.rs` など) | 40 | 40 |
| 大文字小文字を無視した `<名前>` | 505(UTF-16 で 1) | 1(UTF-16 で 1)= MIT の著作権の行とバージョン情報の LegalCopyright の `Yoshitaka` |

- exe: `--engine-check` の version= v7.0.0-beta.1、`--selftest "…Capture_00001 00_10_33.fits" --offline` **25/25**(1.594′・0.916′ 東・1.304′ 北・
  1.4610″/px)。`make_release_assets.py` を通しで走らせ、5 つの検査(version・paths・notices・manual・notebook)が全部 OK、`sha256sum -c` で
  6 つとも OK(exe 以外のアセットの SHA256 は β1 と同じ)。手順書 4 節の数え方も書いたとおりに走らせ、置き換えた exe で 0 か所、β1 の exe で 504 か所と出た。
  `--bench` は既定の実写(ホームの `Downloads\Capture_00001 00_10_33.fits`)を実行時に見つけて、合成 6000×4000 と一緒に測った。
  どれも ZAHYOU_CACHE・ZAHYOU_SETTINGS・LOCALAPPDATA を一時に向けて動かし、利用者の cache.json・gui.json の sha256 は前後で同じ
- テスト: 置き換えを付けたまま `ZAHYOU_OFFLINE_TESTS=1 cargo test --workspace -- --skip live` **266 本通過・失敗 0**(無視 9 本は回していない。
  2 分 59 秒)、`cargo clippy --workspace --all-targets -- -D warnings` 指摘 0。`test_make_release_assets.py` 31 本(置き換えた exe を `ZAHYOU_RELEASE_EXE` で渡して。Windows の
  Python 3.13 と MSYS2 の 3.14 の両方)
- この exe(`d262e975…0921`)は配らない。β2 は 2 節でバージョンを上げ、4 節の手順(置き換え込み)で `target-release` にビルドし直す。`rs/target-check` は消してよい

### v7.0.0-beta.2(2026-10-17 07:23 JST に公開。ユーザーの指示「beta で配布する exe を新しいものに更新して」)

- 公開した β1 のアセットは差し替えず(7 節の 3)、バージョンを上げた新しいプレリリースで出した。β1 の exe の更新の確認に β2 が出る
- タグ `v7.0.0-beta.2` = `native-rs` の `0b73d36`(バージョン上げ・ノートブック・マニュアル・README・app-help.png)。exe は README・写真・マニュアルを
  直す前の同じ木(rs/ は同じ)でビルドした。Release: <https://github.com/Akashi3060/zahyou/releases/tag/v7.0.0-beta.2>
  (本文は β1 の本文に「β1 からの変更」の節を足し、SHA256・大きさ・テストの表を直したもの。リポジトリには入れていない)
- ビルド方法: 4 節のとおり `CARGO_ENCODED_RUSTFLAGS`(置き換え 2 つ)を付けて `target-release` で `cargo clean --release -p zahyou` →
  `cargo build --release -p zahyou --locked`(2 分 36 秒)。exe 14,033,408 バイト `ae4bc3c9…4a41`。作者のホームのパス 0 か所
  (UTF-8・UTF-16)、置き換えた位置情報 `/cargo\registry\src\…` 501・`/zahyou\…` 2
- テスト(同じフラグ・同じ `target-release` で): `cargo test --workspace -- --include-ignored` **279 本通過・失敗 0**(16 分 48 秒)、clippy 指摘 0、
  check_licenses・`gen_notices --check`(213 個、作り直し不要)・test_tools OK、`test_make_release_assets.py` 31 本(この exe を渡して)、
  Python の `dev/test_online_settings.py` 14/14。exe: `--engine-check` の version= v7.0.0-beta.2、`--selftest --offline` 25/25、
  バージョン情報 7.0.0-beta.2・v7.0.0-beta.2・7.0.0.0・IsPreRelease True。`--first-frame` DX12 350〜355 ms・OpenGL 190〜239 ms(各 3 回。README に反映)
- 文書: README・マニュアル v4(33 ページ、作り直し)・ノートブックの `NB_VERSION` を beta.2 に。`app-help.png` を β2 の exe で撮り直した(`--only app-help`)
- アセット(6 節の 5 つの検査が全部 OK、`sha256sum -c` OK、GitHub の digest も全部一致): `zahyou.exe` `ae4bc3c9…4a41`、
  `zahyou_v7_beta.ipynb` `03839c92…259d`(β1 と同じ)、`zahyou_engine.py` `54c4d0d5…22c7`、`zahyou-manual-v4.pdf` `c5a59af1…ae1a`、
  `LICENSE.txt`・`THIRD-PARTY-NOTICES.md` は β1 と同じ
- 出したあと: (a) latest は `v6` のまま。(b) v6 の exe の `--update-check` は「最新版です (v6 / 2026-09-17 版)」。
  (c) β1 の exe は「新しいバージョンがあります: v7.0.0-beta.2 (2026-10-16 版 / 14 MB)」。(d) Release からダウンロードした β2 の exe(SHA256 一致)は
  「最新版です (v7.0.0-beta.2 / 2026-10-16 版)」。日付は GitHub の公開時刻(UTC。22:23Z)の日付なので、日本時間の 10-17 より 1 日前に見える。
  どれも一時の設定で動かし、利用者の cache.json・gui.json の sha256 は前後で同じ。**(e) 別の PC・想定のノート PC は、β1 と同じくまだ**

### 2026-10-18 の追記(ユーザーの指示: 本物の nova での確かめ・動作環境・β1 の案内・超広角・公開ソースのパス)

- **本物の nova.astrometry.net へ送った**(ユーザーが了承。画像は「基準の実写」を選んだ): 配った β2 の exe(`ae4bc3c9…4a41`)で
  `--selftest "…Capture_00001 00_10_33.fits" --online` を、ZAHYOU_CACHE・ZAHYOU_SETTINGS・LOCALAPPDATA を一時に向けて 1 回(12:52〜12:53 JST)。
  自己診断の中で解析を 3 回通すので、提出は 3 件(ジョブ 17123912・17123913・17123914)。3 件とも**星の位置 106 個だけ**で解けた
  (画像そのものは送っていない。nova の original_filename は `json-xy`)。自己診断は 25/25、1.592′・0.915′ 東・1.304′ 北・1.4606″/px
  (オフラインの 1.594′・1.4610″/px と 0.3″ 以内)。キーは既定のキー(環境変数は無し)。利用者の cache.json・gui.json の sha256 は前後で同じ
- **公開しない指定の効き方(実サイト)**: ログインしていない第三者の立場で、調べ物のセッション(claude-research、cookie なしの curl。
  ログイン・送信・人間確認のボタンは押していない)が確かめた。結果は `claude-research\notes\zahyou-nova-visibility-check-20261018.md`(リポジトリの外)
  | | 第三者から |
  |---|---|
  | トップの Recently Submitted Images・Explore・Images の一覧・利用者の Images タブ | **載らない**(前後の番号は載り、3 件だけ飛ばされる) |
  | 詳細ページ(`/user_images/<id>`・`/status/<id>`) | 人間確認の画面へ転送(その先は試していない。コード上は本人以外に見せない) |
  | 検索ページ(`/user_images/search`)・利用者のページ(`/users/<id>`・`/submissions`) | **載る**(番号・サムネイルの URL・時刻・アカウント名・提出数) |
  | 番号が分かれば: `/api/jobs/<id>/info`・`calibration`、`/wcs_file/`、`/axy_file/`、`/rdls_file/`、`/joblog2/`、`/wwt_image/` | **人間確認なしで取れる**(解いた位置と向き・画素スケール、送った星の座標 106 点と画像の大きさ・位置の手がかり、星を点で描いた絵) |

  → 文書の「公開しない指定を付けて送る。ただし第三者に見られることがある」は正しかった。README と マニュアル 2.3 に、何が見えて何が隠れるかを
  具体的に書き足した(exe の［使い方］タブの文は前のままで正しいので、次に exe をビルドするときに合わせるかを決める)。
  なお、**作者のアカウントには、指定なしで送った過去の提出(Images タブに 1560 枚。v6 の astroquery 経由など)が公開のまま並んでいる**。
  隠すには本人がログインして各画像の hide を使う(こちらでは操作していない)
- **動作環境**: 作者がノート PC(Core i7-1360P・RAM 16 GB・SSD 1 TB)で軽快に動くことを確かめた(ユーザーの報告)。README・マニュアル 3 章を
  「RAM 8 GB 以上(推奨 16 GB)」「確かめた PC は 2 台」に直した。7 節の 6 (e) のうち、ダウンロードの警告の出方・RAM 8 GB の PC は、まだ
- **β1 の Release 本文の冒頭に β2 の案内**を足した(`gh release edit v7.0.0-beta.1 --notes-file`。Pre-release のまま、latest は v6 のまま)
- **超広角は考慮しない**(0 節の「決まったこと」)。**公開ソースの作者のパス**: テストと生成スクリプトは f2e1fd5 で外し、残っていた docs の 10 か所と
  `rs/testdata/image_formats.json` の 1 か所(Python のエラー文の中。テストは文の先頭だけを見る)を `C:\Users\<名前>`・`%USERPROFILE%` に伏せた。
  著作権の表示の `Yoshitaka Fujikawa` は意図したもの。**git の履歴には前の commit のパスが残る**(消すには履歴の書き換えが要り、公開済みのタグも
  変わるので行わない)

### v7.0.0(タグ `v7`。2026-10-19 08:38 JST に正式版として公開。ユーザーの指示「動作に問題が無いことが確認できれば、v7 をリリースしたい」)

- 判断の材料(2026-10-18): 使用回数は会話記録・PC の上の跡・GitHub・nova から数えた。実際の利用は、作者の 10/17 の予備観測の画像 9 枚を
  β2 のエンジンで解いたもの(9 枚とも解けた)と、ノート PC での試用。配った exe(β1・β2)の起動は確かめを含めて 27 回、すべて成功、自己診断は毎回 25/25。
  β1 の公開後に、異常終了・誤った答え・本番のテストの失敗は 0 件(見つかったのは作者のパスの混入〔β2 で直した〕、自己診断が利用者の cache.json に
  書く癖〔bd0ecca で直し 7.0.0 に入った〕など、解析の答えに関わらないものだけ)。nova の非公開の提出は 10-14 以後 Claude の確かめの 3 件だけで、
  10/17 の現場の解析は v6 だったとみられる
- 準備(native-rs): v6 用の古いものを消した(gui/・dev/make_notices.py・dev/upload_share.py・直下の THIRD-PARTY-NOTICES.md・zahyou.ipynb・
  マニュアル v3)、ノートブックを zahyou_v7.ipynb に改名、バージョンを 7.0.0 に、README・マニュアル・［使い方］タブを正式版の形に(dfeaa69・c865d0b・
  ede638c・b2ad026・7f1cfbb)。画面写真 13 枚を 7.0.0 の exe で撮り直した(基準の画像は作者の名前の入らない C:\Users\Public\Documents\zahyou-shot に
  コピーして開いた。［解析］の画像欄に作者のホームのパスが写っていたため)。マニュアル v4 を作り直した(33 ページ)。7739799
- exe: 4 節のとおり CARGO_ENCODED_RUSTFLAGS(置き換え 2 つ)を付けて target-release でビルドした(2 分 11 秒)。14,040,576 バイト `5ab3dec6…bae4`、
  作者のホームのパス 0 か所、バージョン情報 7.0.0・v7.0.0・プレリリースのフラグなし。`--selftest --offline` 25/25、`--engine-check` の version= v7.0.0。
  `--first-frame` DX12 376〜387 ms・OpenGL 438〜456 ms(同じ日に交互に測った β2 の exe も同じ値。β2 の公開の日の 350 ms・190〜239 ms との差は PC の状態)
- テスト(同じフラグ・target-release): `cargo test --workspace -- --include-ignored` **284 本通過・失敗 0**(16 分 42 秒)、clippy 指摘 0、
  check_licenses・`gen_notices --check`・test_tools OK、`test_make_release_assets.py` 32 本(この exe を渡して)、`dev/test_online_settings.py` 14/14
- アセット(6 節の 5 つの検査が全部 OK、`sha256sum -c` OK、GitHub の digest も全部一致): `zahyou.exe` `5ab3dec6…bae4`、`zahyou_v7.ipynb` `ab742a79…f784`、
  `zahyou_engine.py` `3c0a2b20…3993`、`zahyou-manual-v4.pdf` `d71eb1d0…76cd`、`LICENSE.txt` `4efc7bab…a3f8`(v6 と同じ)、`THIRD-PARTY-NOTICES.md` `2105f522…aa62`
- 順番: native-rs を push → **v6 の Release 本文のリンク 13 個を b25a42f に固定**(13 個とも 200 を確かめてから。8 節の 3)→ PR #24 を merge commit で
  統合(main = `b70f73a`、木は native-rs の 7739799 と同じ。CI は無い)→ タグ `v7.0.0` で下書き → 本文のリンク 15 個が 200 → `--latest` で公開
  (2026-10-18 23:38 UTC)→ ユーザーの指示でタグを **`v7`** に付け替えた(同じ commit に `v7` を付けて push → `gh release edit v7.0.0 --tag v7`
  で Release を移し、本文の `…/v7.0.0/…` を `…/v7/…` に → どの Release も使わなくなった `v7.0.0` のタグを消した)
- 出したあと(5 節): latest は `v7`。Release からダウンロードした exe の SHA256 は SHA256SUMS.txt と一致。更新の確認(一時の設定で): 7.0.0 は
  「最新版です (v7 / 2026-10-18 版)」、β1・β2・v6 は「新しい版があります: v7」。**v6 の exe のコピーで `--update-apply`** を一時のフォルダーで動かし、
  zahyou.exe が 7.0.0(`5ab3dec6…`)に入れ替わり、v6 の exe が zahyou.exe.bak(`5f771f33…`)として残ることを確かめた。利用者の cache.json・gui.json は前後で同じ
- **配布ページ(Nextcloud)を v7 に差し替えた**(ユーザーの決定どおり)。TrueNAS の root(一時 cronjob)で: zahyou.exe・zahyou_engine.py・
  THIRD-PARTY-NOTICES.md・はじめにお読みください.txt(v7 用に書き直し、BOM 付き UTF-8・CRLF)は `cat >` で中身だけ入れ替え(inode・所有者
  AstroKIT:YoFu・ACL は前のまま)、zahyou_v7.ipynb・マニュアル v4 を足した(所有者と ACL は既存のファイルと同じ)、zahyou_v6.ipynb・マニュアル v3・
  マニュアル v2・スクリーンショット フォルダーを消した(tank/TrueNAS のスナップショットに残る)。LICENSE.txt は同じ中身なので触れていない。
  公開 URL(public.php/webdav)の一覧と、ダウンロードした 6 つの SHA256 が Release のアセットと一致することを確かめた
- 公開のあとに、［使い方］の写真(app-help.png)を撮り直してマニュアルを作り直した(このブランチ。公開の前に撮ったものは「最新版です (v7.0.0)。
  公開されている最新版 v6 より新しいバージョンを使っています」と出ていた)。
- **2026-10-19 09:0x に、マニュアルのアセットを公開のあとの写真で作り直したものに差し替えた**(ユーザーの指示「スクショを新しいものにして」)。
  main(c42dde2)のマニュアル(`8bd78680…b04d`、33 ページ。今の make_manual.py で作り直したものと同じ)を、`make_release_assets.py` で
  アセット一式ごと作り直し(5 つの検査 OK。マニュアル以外の 5 つの SHA256 は前と同じ)、`gh release upload v7 --clobber` で
  `zahyou-manual-v4.pdf` と `SHA256SUMS.txt` を差し替え、本文の SHA256SUMS の行も直した。exe は変えていないので更新の届き方には関係しない。
  配布ページのマニュアルも root の `cat >` で同じものに(inode・所有者・ACL は前のまま)。公開 URL と GitHub からダウンロードして SHA256 が一致した。
  そのため、アセットのマニュアルはタグ `v7`(b70f73a)の木のものではなく、main の c42dde2 のもの(違いは［使い方］の写真だけ)

### 2026-10-19 の後片付け(β の Release を消した・nova の過去の公開分は残す)

- **β版 2 つの Release を消した**(ユーザーの指示「β版二つをリリース自体から消したい」)。`gh release delete v7.0.0-beta.1 --yes`・
  `gh release delete v7.0.0-beta.2 --yes`(`--cleanup-tag` は付けない)。消したあとの Releases は v7(latest)・v6〜v2 だけで、β のアセットの URL
  (`…/releases/download/v7.0.0-beta.N/zahyou.exe` など)は 404。β1 の exe に作者のパスが 504 か所入っていた件(上の「v7.0.0-beta.1」)の始末を兼ねる
- **タグ `v7.0.0-beta.1`(8b7060c)・`v7.0.0-beta.2`(0b73d36)は残した**(→ 2026-10-20 に消した。下の「2026-10-20 の整理」)。`dev/README.md`・`rs/README.md`・`zahyou-net/src/lib.rs` が
  「消した `gui/` などはタグ v7.0.0-beta.2 の木に残っている」と指しているため。タグのページは開けるが、exe はダウンロードできない
- 消す前の本文・アセットの一覧・SHA256SUMS.txt はリポジトリの外の `Documents\claude\zahyou\release-backup\beta-releases-20261019\` にバックアップた
- β の exe の「更新を確認」は Releases の一覧(プレリリースを含む)から同じメジャーバージョンの新しいものを探すので、β が無くなっても v7 が出る
  (README の「β版を使っていた方」の 1 行はそのままで正しい)
- **nova の作者のアカウント(利用者 52918)に公開のまま残る過去の提出は、非公開にしないことにした**(ユーザーの決定)。ログインせずに
  `/users/52918/images` を数え直すと 1,560 件(30 件ずつ 52 ページ。番号は 11022092〜16539871)。試したこと:
  - API キーの `/api/login` で得たセッションは、サイトの画面ではログインにならない(`/dashboard/images` が `/signin` へ転送)。
    `/user_images/<id>/hide` は持ち主でなくても 302 で画像のページへ戻すだけで、何も変えない(1 件試して、一覧に残ったまま)
  - ブラウザーで本人にサインインしてもらう方法は、GitHub でサインインしたアカウントが別の利用者(56859)だったので止めた。
    52918 がどの外部アカウントに結びついているかは分からない。人間確認(`/ask_human`)のボタンは押していない
  - 非公開にするなら、52918 のアカウントでサインインして各画像の hide を使う。番号の一覧と、サインインしたブラウザーから順に送るための
    スクリプトはリポジトリの外の `Documents\claude\zahyou\nova-hide\`

### 2026-10-19 の訂正(v6 の exe は画像ファイルを送っていなかった)

ブログの記事 (4) を書くときの検証で分かった。README・マニュアル 2.3 の「送る前に確かめることはせずに次のものを送ります(v6 と同じです)」は
誤りだった。送る前に聞かないのは v6 と同じだが、**v6 の exe は画像ファイルを送っていなかった**。コードと配った exe を読んで確かめた
(本物の nova へ画像を送るテストはしていない)。

- v6(b25a42f)の `solve_online`: zahyou が検出した星の位置を `solve_from_source_list` で送り、解けなければ astroquery の
  `solve_from_image(選んだ画像のパス)` を呼ぶ(星が 0 個ならはじめからこちら)。`force_image_upload` も `publicly_visible` も付けていない
- astroquery 0.4.10 の `solve_from_image`(`astrometry_net/core.py` 408 行〜): 画像を上げるのは `force_image_upload or self._no_source_detector`
  のときだけ。`photutils.detection` の DAOStarFinder を import できれば、`CCDData.read(画像, unit='adu')` → `sigma_clipped_stats` →
  DAOStarFinder(fwhm=3、しきい値 5σ)で星を数え直し、`solve_from_source_list` で位置を送る。この経路には「photutils の機能を外す」という
  AstropyDeprecationWarning が付いている(将来のバージョンでは画像を上げる側に変わりうる)。`force_image_upload` は 0.4.8 から非推奨(渡すと警告、値は効く)
- **配った v6 の exe**(Release の `zahyou.exe`、107,288,075 バイト)の PyInstaller の中身を読んだ(実行はしていない): `astroquery.version` は 0.4.10、
  `photutils.detection.daofinder` と、import に要る `photutils\CITATION.rst` が入っている。中のエンジンは Release の `zahyou_engine.py` と同じバイトで、
  `force_image_upload` を含まない。`gui/zahyou.spec` も photutils を同梱する(データと hiddenimports)
- `CCDData.read` は FITS しか読めない(astropy 7.1.0 で JPEG・PNG・TIFF は `IORegistryError: Format could not be identified`)。そのため v6 の exe では、
  FITS 以外の画像は 2 段目が例外になり「⚠️ オンライン解析でエラー」→「自動」なら WSL へ移っていた
- v6 のノートブック版: 案内の `!pip install` に photutils が無いので、その手順どおりの環境では画像ファイルを上げていた。photutils のある環境では exe と同じ
- v7 の exe(Rust): 星の位置のリストに nova が「解けない」と答えたとき、または星が 0 個のとき(`pipeline.rs` は 0 個でもオンラインへ進む)、
  画像ファイルの中身とファイル名をそのまま `api/upload` で送る(`zahyou-net/src/nova.rs` の `solve_online_inner`)。時間切れ・中止では送らない
- **v7 のノートブック版**(`zahyou_engine.py` の `solve_online`)は、v6 と同じく `solve_from_image` を `force_image_upload` なしで呼ぶ。案内どおり
  (photutils なし)なら画像ファイルを送るが、photutils の入った環境では v6 の exe と同じく数え直した位置を送り、FITS 以外はそこで失敗する
  (そのときログの「画像そのものを送ります」は事実と違う)。`dev/test_online_settings.py` の 5 はこの経路を試していた。ノートブックの文
  (`dev/nb_settings.py` の「送ることがあります」)は外れていないので直していない。~~exe と同じ動きにそろえるかは決めていない~~
  → **同じ日に exe とそろえた**(下の「2026-10-19 の直し」)

直したもの: README の「nova.astrometry.net へ送るもの」とマニュアル 2.3(v6 との違いを 1 段落にし、星が 0 個のときの一文を足した)、
`rs/README.md`、`rust-port.md` 10.2 節の 1 行、この手順書の 0 節の表。［使い方］タブ(`help_tab.rs`)は v6 に触れていないので直していない
(星が 0 個のときの一文は無い。次に exe をビルドするときに合わせるか決める)。マニュアル v4 を作り直した(33 ページのまま、4,057,790 バイト
`4efcd99c…ec10`。2 回組んで同じバイト)。6 節の `make_release_assets.py` を公開した v7.0.0 の exe で走らせ、5 つの検査が全部 OK、
`sha256sum -c` OK。マニュアル以外の 5 つの SHA256 は v7 の Release のアセットと同じ。`test_make_release_assets.py` 32 本 OK(この exe を渡して)。
~~**v7 の Release のアセットのマニュアル(`8bd78680…b04d`)と配布ページのマニュアルは前のまま**(差し替えるかはユーザーの了承を得てから)~~ → 下のとおり差し替えた

**2026-10-19 14:4x に、マニュアルのアセットと配布ページのマニュアルを作り直したものに差し替えた**(ユーザーの指示「PR #28 を merge したあと、
Release v7 のアセットのマニュアルと SHA256SUMS.txt、配布ページのマニュアルを、作り直したもの(4efcd99c…ec10)に差し替えて」)。

- PR #28 を merge commit で統合(main = `1891069`)。main から `make_release_assets.py`(公開した v7.0.0 の exe)でアセット一式を作り直し、
  5 つの検査が全部 OK、`sha256sum -c` OK。マニュアル以外の 5 つの SHA256 は前と同じ(出力は `%USERPROFILE%\zahyou-dist-v7-manual3`)
- Release v7: `gh release upload v7 --clobber` で `zahyou-manual-v4.pdf`(4,057,790 バイト `4efcd99c…ec10`)と `SHA256SUMS.txt`
  (`aa06349d…1f7f`)を差し替えた。本文は SHA256SUMS の行のほかに、「nova.astrometry.net へ送るもの」の「(v6 と同じです)」を README と
  同じ文に直した(PR #28 と同じ訂正。v6 の exe との違いの段落と、星が 0 個のときの一文)。Release から 7 つともダウンロードして `sha256sum -c` OK、
  GitHub の digest も一致、latest は `v7` のまま。exe は変えていないので更新の届き方には関係しない。前の本文・マニュアル・SHA256SUMS.txt・
  アセットの一覧はリポジトリの外の `Documents\claude\zahyou\release-backup\v7-manual-swap2-20261019\`
- 配布ページ: 新しいマニュアルを `R:\_claude-tmp\zahyou-manual-swap2\` に置き、一時 cronjob(root)で SHA256 が合うときだけ
  `cat 新しいもの > …マニュアルv4.pdf`。inode(232463)・所有者 AstroKIT:YoFu・644・ACL(owner@・group@・everyone@ の 3 つ)は前と同じ。
  作業フォルダーは root で消し、cronjob も消した。公開 URL(public.php/webdav)からダウンロードして `4efcd99c…ec10` で一致、一覧の時刻も新しい。
  `はじめにお読みください.txt` は exe の SHA256 とマニュアルのページ数(33 ページ)だけを書いていて、どちらも変わらないので触れていない
  (nova の段落も「v6 と同じ」とは書いていない)
- そのため、アセットのマニュアルはタグ `v7`(b70f73a)の木のものではなく、main の `1891069` のもの(違いは［使い方］の写真と 2.3 の nova の段落)

### 2026-10-19 の直し(ノートブック版も画像ファイルを送るようにした)

上の訂正で分かった v7 のノートブック版の食い違いを、exe と同じ動きにそろえた。直し方はユーザーが 4 つの案から選んだ(案 B)。

- 直したもの: `dev/zahyou_core.py` の `solve_online` で、作った `AstrometryNet()` のインスタンスにだけ `ast._no_source_detector = True` を立てる。
  astroquery 0.4.10 の `solve_from_image` は `force_image_upload or self._no_source_detector` のとき画像を `api/upload` で上げるので、
  photutils の有無によらず画像ファイルそのもの(ファイル名も)を送る = exe(`nova.rs` の `solve_online_inner`)と同じ。非推奨の警告は出ない。
  クラスの既定は変えない(ほかの `AstrometryNet` には効かない)。`publicly_visible = "n"` はそのまま
- 選ばなかった案(偽の nova で確かめた。手元は astroquery 0.4.10・photutils 2.3.0・astropy 7.1.0・Python 3.13):
  - A `force_image_upload=True`: 画像は送るが、0.4.8 から非推奨で呼ぶたびに AstropyDeprecationWarning が出る。予告どおり引数が消えると `**settings` に落ち、
    `_validate_settings` が `ValueError: Setting force_image_upload is not allowed` を出して画像の段階が必ず失敗する。案内の pip 行は astroquery のバージョンを固定していない
  - C 自前で `api/upload`(ログイン → multipart → 結果待ち → WCS): astroquery の `solve_from_image` に頼らなくなるが、40〜60 行増え、テストも作り直しになる
  - D ログの文だけ直す: photutils の入った環境で JPEG・PNG・TIFF の 2 段目が失敗するのが残る
- 案 B の弱み: astroquery の内部の属性に頼る。予告どおり photutils の経路が消えれば、旗が読まれなくなるだけで画像は送られる。photutils の経路を残したまま
  属性の名前だけが変わると、直す前の動き(数え直した位置を送る・FITS 以外は失敗)に戻る。テストの `patched_nova` がクラスの `_no_source_detector` を読むので、
  名前が消えれば `dev/test_online_settings.py` が AttributeError で落ちて気づける
- テスト(`dev/test_online_settings.py`。偽の nova で、ネットには出ない): 5 を「photutils ありでも画像を送る」に変えた(FITS と JPEG の 2 通り。送ったファイル名・
  photutils の非推奨の警告が出ないこと・クラスの既定が変わらないこと)。4(星の位置 → 画像)は photutils なし・ありの 2 通りに、6(API キーはログインのときだけ)は
  自前の呼び出しで「2 回受け付けてもログインは 1 回」に。**直す前のコード(main の `1891069`)では新しい 3 本(4 の photutils あり、5 の FITS・JPEG)が落ちる**
  (JPEG は `IORegistryError` で何も送らない)。直したあとは 18/18(正本と、組み立てた直下の `zahyou_engine.py`)
- `python dev/build_nb.py` で作り直した。変わったのは `zahyou_engine.py` だけで、`zahyou_v7.ipynb` のセルは同じ(「中身を差し替えたセル: なし」)。
  README・マニュアル 2.3 は exe の動きで書いてあり、v7 のノートブック版の 2 段目には触れていないので直していない(マニュアルも作り直していない)。
  ノートブックの文(`nb_settings.py` の「それで解けなければ画像そのものを送ることがあります」)はそのまま正しい。本物の nova へ送るテストはしていない。
  `test_notebook_run.py` は手元に nbclient が無いので走らせていない(エンジンの読み込みは `test_online_settings.py` が直下のものを exec して確かめている)
- 6 節の `make_release_assets.py` を公開した v7.0.0 の exe(`5ab3dec6…bae4`)で走らせ、5 つの検査が全部 OK、`sha256sum -c` OK。
  Release v7 のアセットと違うのは **`zahyou_engine.py`(`3c0a2b20…3993`、257,532 バイト → `e50459f5…7598`、258,633 バイト)と `SHA256SUMS.txt` だけ**。
  `zahyou_v7.ipynb`(`ab742a79…f784`)・exe・マニュアル(`4efcd99c…ec10`。上の 14:4x の差し替えのあとの値)・`LICENSE.txt`・`THIRD-PARTY-NOTICES.md` は同じ。
  `test_make_release_assets.py` 32 本 OK(この exe を渡して)
  - 新しい worktree では manual の検査が落ちた。`dev/fonts`(.gitignore)の Noto Sans JP を Windows の可変フォントから作り直すと、作るたびに違うバイトになり、
    組んだ PDF も変わるため。PR #28 の worktree(`zahyou-nova-doc`)の `dev/fonts` をコピーすると通った(HackGen は毎回同じバイト)
- ~~**Release v7 のアセットの `zahyou_engine.py` と配布ページの `zahyou_engine.py` は前のまま**(差し替えるかはユーザーの了承を得てから。バージョンは 7.0.0 のまま)~~ → 下のとおり差し替えた

**2026-10-19 15:0x に、エンジンのアセットと配布ページのエンジンを直したものに差し替えた**(ユーザーの指示「PR #30 を merge したあとで、
Release v7 の zahyou_engine.py と SHA256SUMS.txt、配布ページの zahyou_engine.py を差し替えてください(バージョンは 7.0.0 のまま)」)。

- PR #30 を merge commit で統合(main = `a5e61e1`)。main の木から `make_release_assets.py`(公開した v7.0.0 の exe `5ab3dec6…bae4`)でアセット一式を作り直し、
  5 つの検査が全部 OK、`sha256sum -c` OK。エンジン以外の 5 つの SHA256 は前と同じ(出力は `%USERPROFILE%\zahyou-dist-v7-engine`)
- Release v7: `gh release upload v7 --clobber` で `zahyou_engine.py`(258,633 バイト `e50459f5…7598`)と `SHA256SUMS.txt`(`d2367332…1673`)を差し替えた。
  本文は「`SHA256SUMS.txt` の中身」のエンジンの行だけを書き換えた(元の本文との違いはその 1 行。nova へ送るものの段落は exe の動きで書いてあり、
  ノートブックの 2 段目に触れていないので直していない)。Release から 7 つともダウンロードして `sha256sum -c` OK、GitHub の digest も一致、draft でも
  prerelease でもなく、latest は `v7` のまま。exe は変えていないので更新の届き方には関係しない。前の本文・エンジン・SHA256SUMS.txt・アセットの一覧と、
  配布ページの差し替えのスクリプトと記録は、リポジトリの外の `Documents\claude\zahyou\release-backup\v7-engine-swap-20261019\`
- 配布ページ: 新しいエンジンを `R:\_claude-tmp\zahyou-engine-swap\` に置き、一時 cronjob(root)で、今の中身が `3c0a2b20…3993` で新しいものが
  `e50459f5…7598` のときだけ `cat 新しいもの > zahyou_engine.py`。inode(2097915)・所有者 AstroKIT:YoFu・644・ACL(owner@・group@・everyone@ の 3 つ)は
  前と同じ。作業フォルダーは root で消し、cronjob も消した。公開 URL(public.php/webdav)からダウンロードして `e50459f5…7598` で一致。
  一覧(PROPFIND)は、ダウンロードする前は古い大きさと時刻のままで、ダウンロードしたあとに 258,633 バイト・15:02:39 JST になった(外部ストレージの変化は触れたときに拾う)。
  `はじめにお読みください.txt` は exe の SHA256 だけを書いていて、nova の段落(「それで解けなければ画像ファイルそのものを送ります」)も今の動きと合うので触れていない
- 前のエンジン(`3c0a2b20…3993`)をダウンロードした人には、photutils の入った環境で 2 段目が画像を送らない(FITS 以外は失敗する)ままになる。バージョンは 7.0.0 のままなので、
  ノートブックのバージョンの表示では見分けられない(ファイルの SHA256 で見分ける)

### 2026-10-19 の直し(動作環境から「リモート デスクトップ」「GPU のドライバーが無い PC」を外した)

ユーザーの指示(親のセッション経由):「掩蔽観測のときリモートデスクトップで使う人はいないはずなので記載しなくてよい」
「掩蔽観測で使用するノートPCには内蔵GPUなどがあるはずなのでGPUドライバーが無いPCについても記載しなくてよい」。マニュアルのアセットと配布ページも差し替える。

- PR #32(docs-drop-rdp-gpu、`a718326`)を merge commit で統合(main = `95dcbb9`)。README の「確かめた PC は 2 台です」の囲みと
  マニュアル 3 章の同じ囲みを「RAM 8 GB の PC では、まだ確かめていません。」だけにした(RAM 8 GB は外す指示に入っていないので残した)。
  マニュアル v4 は 33 ページのまま 4,057,726 バイト `ec84638a…4644`(2 回組んで同じバイト)。
  exe の中の文(`rs/app/src/main.rs` 164 行の、画面が開けないときの助言「リモート デスクトップや仮想マシンの中では…」)と、
  開発の記録(`rust-port.md`)・コードのコメントは触っていない(指示どおり。exe をビルドし直すことになるため)
- main から `make_release_assets.py`(公開した v7.0.0 の exe)でアセット一式を作り直し、5 つの検査が全部 OK、`sha256sum -c` OK。
  マニュアル以外の 5 つの SHA256 は、PR #31 で差し替えたあとの Release のアセットと同じ(出力は `%USERPROFILE%\zahyou-dist-v7-manual4`)
- Release v7: `gh release upload v7 --clobber` で `zahyou-manual-v4.pdf`(`ec84638a…4644`)と `SHA256SUMS.txt`(`10d169ff…a5ca`)を差し替えた。
  本文は SHA256SUMS のマニュアルの行と、動作環境の「RAM 8 GB の PC・リモート デスクトップ・GPU のドライバーが無い PC では、まだ確かめていません。」を
  「RAM 8 GB の PC では、まだ確かめていません。」に(違いはその 2 行)。Release から 7 つともダウンロードして `sha256sum -c` OK、本文も用意したものと同じ、
  latest は `v7` のまま。前の本文・マニュアル・SHA256SUMS.txt・アセットの一覧・配布ページの txt は、リポジトリの外の
  `Documents\claude\zahyou\release-backup\v7-manual-swap3-20261019\`
- 配布ページ: マニュアルと `はじめにお読みください.txt`(動作環境の段落に同じ文があった)を、一時 cronjob(root)で、今の中身と新しい中身の
  SHA256 が両方とも思ったとおりのときだけ `cat 新しいもの > …` で入れ替えた。マニュアルは `4efcd99c…ec10` → `ec84638a…4644`(inode 232463)、
  txt は 15,140 バイト `d69ee6fa…4391` → 15,063 バイト `ea15d975…d664`(inode 2097551。BOM 付き UTF-8・CRLF のまま、その 1 文を 2 行から 1 行にしただけ)。
  所有者 AstroKIT:YoFu・644・ACL(owner@・group@・everyone@ の 3 つ)は前と同じ。作業フォルダー(`R:\_claude-tmp\zahyou-manual-swap3`)は root で消し、
  cronjob も消した。公開 URL(public.php/webdav)から 2 つともダウンロードして SHA256 が一致

### 2026-10-19 の直し(マニュアル 6.3 の「ビニングやレデューサーで画角を広げて」)

ユーザーの指示(親のセッション経由):「マニュアル 6.3 節の「ビニングやレデューサーで画角を広げて」を、6.2 節に合わせて
「レデューサーで画角を広げて(ビニングしても画角は変わりません)」に直す」。マニュアルのアセットと配布ページも差し替える。

- PR #34(docs-binning-fov、`48047a2`)を merge commit で統合(main = `de75909`)。6.3 節の囲みを
  「レデューサーで画角を広げてください（ビニングしても画角は変わりません）。」に。マニュアル v4 は 33 ページのまま 4,057,756 バイト
  `92faed8a…eace1`(2 回組んで同じバイト)。同じ書き方は README・［使い方］タブ・exe とエンジンの文・Release 本文・配布ページの txt には無く、
  リポジトリでは v5 の開発メモ `CODE_REVIEW_v5.md` 380 行(「ビニングやモザイクで画角を稼ぐか」)だけ(触っていない)
- main から `make_release_assets.py`(公開した v7.0.0 の exe)でアセット一式を作り直し、5 つの検査が全部 OK、`sha256sum -c` OK。
  マニュアル以外の 5 つの SHA256 は今の Release のアセットと同じ(出力は `%USERPROFILE%\zahyou-dist-v7-manual5`)
- Release v7: `gh release upload v7 --clobber` で `zahyou-manual-v4.pdf`(`92faed8a…eace1`)と `SHA256SUMS.txt`(`a0297e0a…d53d`)を差し替え、
  本文は SHA256SUMS のマニュアルの行だけを直した。Release から 7 つともダウンロードして `sha256sum -c` OK、本文も用意したものと同じ、latest は `v7` のまま。
  前の本文・マニュアル・SHA256SUMS.txt・アセットの一覧は、リポジトリの外の `Documents\claude\zahyou\release-backup\v7-manual-swap4-20261019\`
- 配布ページ: マニュアルだけを、一時 cronjob(root)で、今の中身が `ec84638a…4644` で新しいものが `92faed8a…eace1` のときだけ `cat >` で入れ替えた
  (inode 232463・所有者 AstroKIT:YoFu・644・ACL は前と同じ)。`はじめにお読みください.txt` にはマニュアルの SHA256 もこの文も無いので触れていない。
  作業フォルダー(`R:\_claude-tmp\zahyou-manual-swap4`)は root で消し、cronjob も消した。公開 URL からダウンロードして `92faed8a…eace1` で一致

### 2026-10-20 の整理(ブランチ・β のタグ・作業フォルダーを main に一本化)

ユーザーの指示「ブランチとタグが増えすぎなので整理して。main に統合できるものは一本化して」。

- **ブランチは main だけにした**。消したのは 15 本(手元と GitHub の両方): native-solver・native-rs・v6・v7-after-release・
  v7-beta-cleanup・v7-manual-swap〜v7-manual-swap4・v7-engine-swap・nb-nova-image-upload・docs-nova-v6-upload・
  docs-drop-rdp-gpu・docs-binning-fov(と、この整理の PR のブランチ)。v6 以外の 14 本は、main に無い commit が 0 だった。
  v6 ブランチの 2 commit(97215f5・fecece4。2026-08-31)は、main の ecf7618(タグ v6 = Release v6)と同じ作業の前の形で、
  main はその先の b25a42f まで進んでいる(Release v6 の本文のリンクも main の b25a42f を指す)ので、統合せずに消した。
  v6 はタグとブランチが同じ名前で、`git` が「v6 is ambiguous」と言っていたのも、これで無くなった
- **β のタグ 2 つ(v7.0.0-beta.1・v7.0.0-beta.2)を消した**。どちらの commit も main の歴史にあるので失われない。
  消した gui/ などを指す手順と注釈(dev/README.md・rs/README.md・zahyou-net/src/lib.rs・rs/testdata/gen_net.py・この文書の 6 節)は、
  先に commit `0b73d36`(旧タグ v7.0.0-beta.2)を指す形に直した。残るタグは Release が使う v2〜v7 の 6 つ
- **作業フォルダーは `GitHub\zahyou` 1 つ(main)にした**。git worktree の zahyou-rs・zahyou-nova-doc・zahyou-nova-nb を外した
  (どれも変更・未 push 無し)。zahyou-rs の rs/target*(ビルドの作り置き)も一緒に消えたので、次に exe をビルドするときは最初からビルドし直す。
  `dev/fonts` の NotoSansJP は zahyou-nova-doc のものに入れ替えた(main のマニュアル v4 は、このフォントで組むと一字一句同じ PDF になる。
  ほかの 2 組では一致しなかった)
- 整理の前の全部の参照(ブランチ・タグ・stash)は、リポジトリの外の `Documents\claude\zahyou\repo-backup\` に bundle でバックアップた

### 2026-10-24 の決定(バージョン名を v7・v8 のような整数の形に)

ユーザーの指示「v8 でいいのでは? 現在の v7.0.0 も v7 でいいと思う」による。

- **バージョン名は整数の形**: 画面・ログ・exe の ProductVersion・ノートブックの NB_VERSION は、Cargo のバージョンから末尾の 0 を省いた形にした
  (7.0.0 → `v7`、8.0.0 → `v8`)。作るのは `rs/app/build.rs` の `version_label`。手順は 2 節に書き直した。
  - Cargo のバージョンは cargo の決まりで数 3 つのまま(`7.0.0`)。exe の FileVersion もそのまま。
  - 次のバージョンは v8(Cargo のバージョン `8.0.0`)。バージョンを上げるときはメジャーバージョンを上げる。
- **配っている v7 の exe との関係**: タイトルと ProductVersion は `v7.0.0` のまま(作り直していない)。
  - 更新の確認は足りない部分を 0 として読むので、タグ `v8` を 8.0.0 と読んで案内する。
  - README の「入れ替えの節のウィンドウのタイトル」(`zahyou v7.0.0 — …`)とマニュアルのバージョンの文字は、配っている exe とマニュアルの事実なので v8 を出すまで残す。
- **Release のタイトル**: v7 の Release のタイトルを「zahyou v7.0.0」から「zahyou v7」に直した(`gh release edit v7 --title`)。latest は v7 のまま。
  本文の「v7.0.0」(β版の案内の行と、比較の表の見出し)は直していない。
- **ノートブックの名前**: `zahyou_v<大きな版>.ipynb`。`dev/build_nb.py` と `rs/tools/make_release_assets.py` が Cargo のバージョンから名前を決める
  (バージョンを上げたら `git mv` で改名する。2 節の 3)。
- **テスト**:
  - `version_text` は、画面のバージョン名を cargo が分けた数から組み立て直したバージョン名と比べる。
  - `version_in_docs_matches_cargo` は、NB_VERSION がバージョン名か、直下に `zahyou_v<大きな版>.ipynb` があるかも見る。
  - `test_make_release_assets.py` に `version_label`・`notebook_repo_path` のテストを足した。

### v8 の準備(2026-10-24。ユーザーの指示「次のバージョンを v8 として準備して。…Release の公開と配布ページの差し替えの前に確認して」)

ブランチ `v8`(worktree `GitHub\zahyou-v8`)。中身は main(13 節の高速化・14 節の解の判定の直し・バージョン名を整数の形にする PR #43・
見送った候補のログと `tune_gain_hyps0` を 1e6 にする PR #45)に、次のバージョン上げを足したもの。

- **バージョン**: `rs/Cargo.toml` を `8.0.0` に(バージョン名 `v8`)。`Cargo.lock` は cargo が更新した。2 節の表のとおり、次のものを直した。
  - `zahyou_v7.ipynb` を `zahyou_v8.ipynb` に改名(git mv)
  - `NB_VERSION = "v8"` にして、`build_nb.py` で直下のエンジンを作り直した
  - `gen_notices.py` で同梱物の表示を作り直した(MIT の範囲の一覧のノートブックの名前)
  - README・`dev/make_manual.py`・`dev/README.md` を v8 向けにした。v7 で測った表は v7 の値のまま断りを入れ、比較の表は v7 の行のまま
  - `app-help.png` を撮り直し、マニュアル v4 を作り直した(33 ページ。表紙は 1 ページ)
- **PR #45 の取り込み**(2026-10-25。ユーザーの指示「tune_gain_hyps0 を 1e6 に上げて、#45 の見送りのログと一緒に v8 に入れて。比べ…をやり直し、exe と配布ファイルを作り直して。公開の前にまた確認して」):
  - #45 は、見送った候補をログに出すことと、`tune_gain_hyps0` を 1e5 から 1e6 に上げることの 2 つ。merge commit で main(`544e6ce`)に入れ、main を v8 に取り込んだ(`eccceab`)。
  - 比較のやり直し(比較の画像 155 枚・既知の誤った解・4100 系だけの組・弱くて遅く見つかる正しい解の 158 通り)は rust-port.md 14.7 節。
  - README の v8 の説明に、弱い答えを受け入れないことがある(v7 が 10 万個を超えてから解いた 13 通り中 2 通り)ことと、見送った候補のログを書き足した。
  - exe とアセットは下のとおり作り直した。10-24 にビルドした exe(14,243,328 バイト・`5bae6911…`)とアセットは、`%USERPROFILE%\zahyou-dist-v8-prev-20261024` に残してある(出していない)。
- **exe**(2026-10-25 にビルドし直した): 4 節の置き換えを付けてビルドした。
  - 14,245,376 バイト、SHA256 `86d1e160ff3ae5565d78b699164ad1aefb17932734442843cd2c639578b5419f`。作者のホームのパスは 0 か所(`/cargo` 502・`/zahyou` 2)
  - `--engine-check` の version=v8、`--selftest --offline` 25/25
  - `--update-check` は「最新版です (v8)。公開されている最新版 v7 より新しいバージョンを使っています。」
  - 最初の描画まで: DirectX 12 で 0.39〜0.47 秒、OpenGL で 0.46〜0.56 秒(3 回ずつ。README の「起動と大きさ」とマニュアル 3.2 に入れ、マニュアルを作り直した。
    10-24 の exe では 0.39〜0.45 秒・0.48〜0.55 秒)
  - 道具: rustc 1.94.0・cargo 1.94.0(MSYS2)・gcc 15.2.0
- **テスト**: どれも 4 節の置き換えを付けて回した。
  - 10-24: `cargo test --workspace -- --include-ignored --skip live` で、main(#43)を取り込む前に 320/320(20 分 41 秒)、取り込んだあとに 321/321(17 分 16 秒)。
    `cargo test --workspace -- --skip live` で 311 本通過・失敗 0、`clippy -D warnings` 指摘 0、`test_make_release_assets.py` 通過。
  - 10-25(#45 を取り込んだあと): `cargo test --workspace -- --include-ignored --skip live` で **323/323**(15 分 17 秒。`negative_dense_accept_rule` を含む)、
    `clippy -D warnings` 指摘 0、`dev/test_solver_core.py` 46/46、`dev/test_solver_real.py --engine --both` 62/62
    (56 件は一度に回し、手元に無かった合成の画像 sim_a0・sim_a1・sim_c0 の 6 件は、`GitHub\zahyou\dev` からコピーして回し直した)、
    `test_make_release_assets.py`(この exe を渡して)34 本通過。利用者の cache.json・gui.json は前後で同じ。
- **アセット**(6 節): `%USERPROFILE%\zahyou-dist-v8`。5 つの検査が全部 OK で、`sha256sum -c` も OK だった。

```
86d1e160ff3ae5565d78b699164ad1aefb17932734442843cd2c639578b5419f  zahyou.exe
ab742a7918588ae14b160a5e281b022200ea8108f12c7bd3a95d5cf111aaf784  zahyou_v8.ipynb
6cc22cf508086ba2fff83cc954b2bac5abb9208ecc17870ba9094efac65709d0  zahyou_engine.py
3ab992146040590ee20ac4b8b4ff6f1736e6f6fc94273c6e5ba1c96f07b3644b  zahyou-manual-v4.pdf
4efc7babf6be215d508636aefa67428a28d1c9977b02d1b580c47b26dd34a3f8  LICENSE.txt
f677908c1c64fc1965de7076c670f5ed7ef6cf773a6296be35b35e60e40b451e  THIRD-PARTY-NOTICES.md
```

  - `zahyou_v8.ipynb` はセルの中身が v7 と同じなので、SHA256 も v7 の `zahyou_v7.ipynb` と同じ。
  - 10-24 のアセットから変わったのは `zahyou.exe`・`zahyou_engine.py`(#45)・`zahyou-manual-v4.pdf`(起動の時間)の 3 つ。
  - セル C の出力の例は、v6 で走らせたときの「zahyou v6」のまま(8 節の 3 の任意の差し替えはしていない)。
- **残り**(ユーザーの了承のあとで、この順に)。**ブランチ `v8` とタグ `v8` が同じ名前にならないよう、タグの前にブランチを消す**(v6 で踏んだ ambiguous の問題。8 節の 3):
  1. `gh pr merge 44 --repo Akashi3060/zahyou --merge`(`--delete-branch` は付けない。worktree が使っているので手元の削除で止まる)
  2. ブランチを消す: `git push origin --delete refs/heads/v8` → `git worktree remove …/zahyou-v8` → main を fetch・pull → `git branch -d v8`
  3. タグ: `git tag v8 <merge の SHA>` → `git push origin refs/tags/v8`。`git ls-remote origin refs/heads/v8 refs/tags/v8` が `refs/tags/v8` だけを出すことを確かめる
  4. Release を下書き(タイトルはバージョン名):
     `gh release create v8 --repo Akashi3060/zahyou --verify-tag --draft --title "zahyou v8" --notes-file <本文> "$DIST/zahyou.exe" "$DIST/zahyou_v8.ipynb" "$DIST/zahyou_engine.py" "$DIST/zahyou-manual-v4.pdf" "$DIST/LICENSE.txt" "$DIST/THIRD-PARTY-NOTICES.md" "$DIST/SHA256SUMS.txt"`。
     `gh release view v8 --json isPrerelease,isDraft,name,assets` で prerelease=false・タイトル・アセット 7 つ・digest を見てから、
     `gh release edit v8 --repo Akashi3060/zahyou --draft=false --latest` で出す。`releases/latest` の tag_name が v8 になったか確かめる
  5. 8 節の 5 の確かめ: アセットの digest が SHA256SUMS.txt と同じ、本文の大文字の SHA256 が zahyou.exe の digest と同じ、配っている v7 の exe(一時の LOCALAPPDATA)の
     「更新を確認」で v8 が出て、「更新する」で入れ替わり、`zahyou.exe.old` が v8 の起動で消えること
  6. 配布ページ(Nextcloud)の差し替え(8 節の配布ページの手順。TrueNAS の root で行う):
     - 中身を替える(`cat 新 > 今`。inode・所有者・ACL はそのまま): `zahyou.exe`・`zahyou_engine.py`・`THIRD-PARTY-NOTICES.md`・
       `…マニュアルv4.pdf`(アセットの `zahyou-manual-v4.pdf` と同じ中身)・`はじめにお読みください.txt`(v8 向けに書き直したもの。BOM 付き・CRLF のまま。
       v8 の exe の SHA256 と、v7・v6・β からの入れ替え、`zahyou_v8.ipynb`)
     - 名前を替える: `zahyou_v7.ipynb` → `zahyou_v8.ipynb`(中身は同じなので root で `mv`。inode・所有者・ACL が残る)
     - 触らない: `LICENSE.txt`(同じ)・`SHA256SUMS.txt`(配布ページのものはインデックスファイルの zip 用)・インデックスファイルの zip
     - 最後に公開 URL からダウンロードして SHA256 を確かめる
  7. wiki(GitHub の zahyou.wiki)で、v7 を今のバージョンとして書いている所を v8 に(v7 で測った記録は残す)
  8. v7 の Release の本文の誤り: 「中身が本物か確かめたい方は」の大文字の SHA256(`AE4BC3C9…`)は β2 の exe の値で、
     v7 の zahyou.exe の digest(`5AB3DEC6…`)と違う。直すなら `gh release edit v7 --notes-file`(ユーザーの了承のあとで)

### v8(タグ `v8`。2026-10-25 12:16 JST に公開。ユーザーの指示「v8 を公開して、配布ページも差し替えて。」)

上の「残り」の 1〜6 をこの順に行った。7・8 は同じ日にユーザーの指示「wiki で v7 を今のバージョンとして書いている所を v8 に直して。v7 の Release 本文の誤った大文字の SHA256 も直して。」で行った(下の 7・8)。

1. PR #44 を merge commit で main へ(`f3ff657`)。
2. ブランチ `v8` を消した(origin・worktree・手元)。
3. タグ `v8` を `f3ff657` に打って push。`git ls-remote` は `refs/tags/v8` だけを出した。
4. 下書きを作り、確かめた: prerelease=false・タイトル「zahyou v8」・アセット 7 つ。アセットの digest は 6 つとも SHA256SUMS.txt と同じ。
   本文のリンク 17 個はどれも 200、本文の大文字の SHA256 は zahyou.exe の digest と同じ。そのあと `--latest` で出し、`releases/latest` は v8 になった。
5. 配っている v7 の exe(Release v7 からダウンロードした `5ab3dec6…`)のコピーを一時のフォルダーに置き、一時の LOCALAPPDATA で `--update-check --update-apply` を動かした。
   - 「新しいバージョンがあります: v8 (2026-10-25 版 / 14 MB)」と出て、ダウンロードした exe の SHA256 が一致し、入れ替わった(`zahyou.exe` = `86d1e160…`、`zahyou.exe.old` = v7)。
   - v8 を画面で 1 回起動すると、`zahyou.exe.old` が消えた(API キーを空にしてオフラインのみで起動し、起動したその 1 つだけを PID で閉じた)。
   - 利用者の cache.json・gui.json は前後で同じ。
6. 配布ページを差し替えた。TrueNAS の root(一時 cronjob)で、スクリプトは先に新しいファイルの SHA256 と、今の中身が v7 であることを確かめる。
   - `cat >` で中身を入れ替えたもの: `zahyou.exe`・`zahyou_engine.py`・`THIRD-PARTY-NOTICES.md`・マニュアル v4・`はじめにお読みください.txt`(v8 向け。BOM 付き・CRLF)。
     inode・所有者(AstroKIT:YoFu)・ACL は前のまま。
   - `zahyou_v7.ipynb` は中身が v8 と同じなので、`mv` で `zahyou_v8.ipynb` にした。
   - 公開 URL(public.php/webdav)から 6 つをダウンロードして、SHA256 がアセットと同じことを確かめた。一覧に v7 の名前は残っていない。
   - 置き場の `_claude-tmp` は root で消した。スクリプト・ログ・本文・説明文のバックアップは作者の手元の `Documents\claude\zahyou\release-backup\v8-release-20261025\`。
7. wiki の 11 ファイル(Home・_Sidebar ほか)を v8 に直した(wiki の `634ad4e`)。Home に「v8 で変わったこと」、更新とアンインストールに「v7 から入れ替える」を足し、
   ノートブックの名前・タイトルの例・起動と大きさを v8 に。v7 で測った表と、ほかのソフトとの比較(v7.0.0 で測った)は、v7 の値のまま断りを入れた。
8. v7 の Release の本文の大文字の SHA256 を、v7 の zahyou.exe の digest(`5AB3DEC6…`)に直した(変えたのはその 1 行だけ。latest は v8 のまま)。
   直す前と後の本文は作者の手元のバックアップ(上と同じフォルダー)。

### 2026-11-07 の直し(ビルドする道具を Rust 1.99.1・gcc 16.2 に。ユーザーの指示「1.99 と gcc16 に上げたほうがいいか? 上げて問題ないならば実行して」)

作者の PC の MSYS2 が、毎日の `pacman -Syu` で rustc 1.94.0 → 1.99.1(cargo も)、gcc 15.2.0 → 16.2.0、LLVM 21 → 23 に上がっていた。
1.94 に戻すと LLVM・gcc の実行時ライブラリまで戻すことになり、MSYS2 では一部だけ古いバージョンに留められない。そのため今のバージョンに合わせた。

1. clippy の `-D warnings` で増えた 54 か所を、出力を変えずに直した(PR #50、`374c016`)。1.94.0 でも 0 件。
   `cargo test --workspace -- --include-ignored --skip live` は 1.99.1・1.94.0 とも 323 本が通過。
   実写の画像で `--selftest --offline` を走らせると、出力の全文が main と同じだった。
2. gcc 16 で `gcc-libs` が `libgcc`・`libstdc++` などに分かれ、`share/licenses/gcc-libs/COPYING.RUNTIME` が無くなった。
   そのため `gen_notices.py` が「実行時ライブラリの表示のファイルがありません」で止まっていた。
   - 結合される `libgcc.a`・`libgcc_eh.a` は `gcc` パッケージのものなので(`pacman -Qo`)、`cargo_deps.TOOLCHAIN_PARTS` の元のファイルをその `share/licenses/gcc/COPYING.RUNTIME` にした。
   - 本文は gcc-libs 15.2.0-13 のものとバイト単位で同じ(SHA256 `9d6b43ce…`)。
3. `rs/THIRD-PARTY-NOTICES.md` を作り直した。変わったのは次の 4 つ。`check_licenses.py` は許可リストの外のライセンス 0 件、本文 35 種。
   - 道具のバージョン
   - 上のファイルの置き場所
   - 標準ライブラリの rlib の `windows_targets` → `windows_link`(どちらも標準ライブラリの一部で、ライセンスは同じ)
   - Rust の配布物の表示(実行時-1)にある Unicode のファイルの並び
4. 1.99.1 の `rustc --print link-args` で静的に結合されるものは、前と同じだった(`-lgcc -lgcc_eh -l:libpthread.a -lmingw32 -lmingwex` と crt2.o)。
   `cargo build --release -p zahyou --locked` の exe が読み込む DLL(`objdump -p`)は、公開中の v8 の exe と一覧が同じ。
   MSYS2 の DLL(libgcc_s・libwinpthread など)は使わず、配った PC でそのまま動く。

この時点では Release を出していない。v8 の exe(1.94.0 でビルドしたもの)は今のまま配る。次に中身が変わるバージョン(8.0.1 か 8.1)から、1.99.1・gcc 16.2.0 でビルドする。

### v9 の準備(2026-11-17。ユーザーの指示「推奨どおり直す」→「v9 を準備する」。Release の公開と配布ページの差し替えは了承のあとで)

ブランチ `release-v9`(PR #53 のブランチ `ui/standard-terms` の上)。中身は、画面・ログ・配布物の造語を一般の用語にそろえた PR #53
(文書は PR #52 で先に直した)と、次のバージョン上げ。exe の解析のしくみと答えは v8 と同じ。
11-17 の夕方に main(PR #54 の合成星野のテストの直しと、PR #56 のノートブック版の拡張モジュール zahyou-native)をマージした(`0b8e47a`)。
- 競合は 4 ファイル(この文書・pipeline.rs のテスト・gen_notices.py・make_release_assets.py)。両方の変更を残し、#56 で足された文も一般の用語にそろえた
- 2 節の表の 12 のとおり、`rs/py/Cargo.toml` を 9.0.0 にし、`rs/py/Cargo.lock` と `rs/py/THIRD-PARTY-NOTICES.md` を作り直した
- README・マニュアル 4.3・wiki に、セル A の 2 つ目の pip の行(`expanded_assets/v9`)と zahyou-native の説明を足した
- exe のソースはテスト(pipeline.rs の `version_in_docs_matches_cargo`)しか変わっていないので、exe はマージの前と同じものになる(下で確かめた)

- **バージョン**: `rs/Cargo.toml` を `9.0.0` に(バージョン名 `v9`)。2 節の表のとおり、次のものを直した。
  - `Cargo.lock`(cargo が更新)、`zahyou_v8.ipynb` → `zahyou_v9.ipynb`(git mv)、`NB_VERSION = "v9"` と `build_nb.py`、`gen_notices.py`
  - README・`dev/make_manual.py`・`dev/README.md` を v9 向けに(v9 で変わったこと・v8 から入れ替える・ノートブックの名前・起動と大きさ)。
    v7・v8 で測った表は、その値のまま断りを入れた
  - `app-help.png` を v9 の exe で撮り直し(`app-prepare.png`・`app-index.png` は PR #53 で撮り直した)、マニュアル v4 を作り直した(34 ページ)
  - wiki は手元のブランチ `ui-standard-terms` に v9 向けの直しまでコミットしてある(push していない)
- **道具**: rustc 1.100.0・cargo 1.100.0(MSYS2)・gcc 16.2.0。11-07 のあと、MSYS2 の毎日の更新で 1.99.1 → 1.100.0 に上がっていた。
  - `clippy -D warnings` で増えた `needless_range_loop` 3 か所(`zahyou-index` の kdtree.rs 2・`zahyou-image` の jpeg.rs 1)を、出力を変えずに直した
    (配列を同じ順に足す・同じ範囲を同じ値で埋める)
  - cargo の新しい警告「unused workspace dependency」4 件(bytemuck・memmap2・rfd・ureq。各クレートが自分でバージョンを書いている)は、ビルドに影響しないので残した
  - exe が読み込む DLL(`objdump -p`)は v8 の exe と同じ一覧
- **exe**: 4 節の置き換えを付けてビルドした。
  - 14,115,840 バイト、SHA256 `5f97551b1f77048a0d5aea1303de10efef4a0e8b66a71b54b53f9d4c82050a66`。作者のホームのパスは 0 か所(`/cargo` 500・`/zahyou` 2)
  - main をマージしたあとでビルドし直した。マージの前の exe(`e099e780…`)とは、PE の見出しの時刻(TimeDateStamp)と
    チェックサムの 4 バイトしか違わない(コードは同じ)。配るのはマージのあとの exe
  - `--engine-check` の version=v9、`--selftest --offline` 25/25
  - `--update-check` は「最新版です (v9)。公開されている最新版 v8 より新しいバージョンを使っています。」
  - 最初の描画まで: DirectX 12 で 0.44〜0.46 秒、OpenGL で 0.26〜0.35 秒(3 回ずつ。README の「起動と大きさ」・マニュアル 3.2・wiki の動作環境)
- **テスト**(4 節の置き換えを付けて):
  - `cargo test --workspace -- --include-ignored --skip live` で **323/323**(clippy を直す前と直したあとの 2 回。どちらも約 17 分)
  - `cargo clippy --workspace --all-targets -- -D warnings` 指摘 0、`test_make_release_assets.py`(この exe を渡して)34 本通過
  - `dev/test_solver_core.py` 46/46、`dev/test_solver_real.py --engine --both` 62/62
  - `dev/test_solver_synth.py` は 63/64。落ちる `ra0` は main でも同じで、Python では 60 秒に収まったことの無い場面
    (PR #54 で、失敗の説明の星の順位を解法の並びで数えるように直した。タイムアウトは 60 秒のまま)。
    同じ日に、ユーザーが「Python で遅いのは既知の失敗として受け入れる」と決めた(テストは直さず、FAIL のまま。dev/README.md にも書いた)
  - `dev/test_notebook_run.py` は nbclient が入っていないので、このときは走らせていない。公開のあと(11-17 の夜)に、一時の venv
    (`--system-site-packages` に nbclient・nbformat・ipykernel を足したもの)で走らせ、zahyou-native なし・あり(Release の Windows の wheel)とも 5/5
- **アセット**(6 節): `%USERPROFILE%\zahyou-dist-v9`(main をマージする前に作ったもの。wheel はまだ無いので、wheels の検査は飛ばした)。
  5 つの検査が全部 OK で、`sha256sum -c` も OK だった。wheel 4 つを足すと 11 個になる。

```
5f97551b1f77048a0d5aea1303de10efef4a0e8b66a71b54b53f9d4c82050a66  zahyou.exe
a2c4491a51b88aa025c466e7523f28e1191831f09fcc529b3b2869c923039123  zahyou_v9.ipynb
2962b0a65a4a92a9494657aa027bc47fcfd4c2eeb30bfe8d8dc5a4de65becc9b  zahyou_engine.py
ea1c23684b8e67cddddf0afb332d0e7e8bb44001325d02dd10d887e135b187a7  zahyou-manual-v4.pdf
4efc7babf6be215d508636aefa67428a28d1c9977b02d1b580c47b26dd34a3f8  LICENSE.txt
891c046d749baf2cef4efdd778a67dd40658344b7eb38b189530e386276b4a05  THIRD-PARTY-NOTICES.md
```

  - `zahyou_v9.ipynb` は、セル C の説明の文言が変わったので v8 と中身が違う(配布ページでは中身を入れ替えてから改名する)
  - Release の本文と配布ページの `はじめにお読みください.txt` の下書きは、作者の手元の `Documents\claude\zahyou\release-backup\v9-release-20261117\`
- **残り**(ユーザーの了承のあとで、この順に。v8 のときの手順と同じ):
  1. PR #55 を merge commit で main へ(`release-v9` のブランチ。#53 の commit も入るので #53 も merge 済みになる)
  1b. main で wheels ワークフローを動かし、wheel 4 つを `$USERPROFILE/zahyou-wheels-v9` へダウンロードして、
      `make_release_assets.py --wheels` でアセット 11 個(マニュアル・SHA256SUMS を含む)を作り直す。Release の本文の SHA256SUMS もそれに合わせる
  2. ブランチ `release-v9` と `ui/standard-terms` を消す(どちらもタグと同じ名前ではないが、片付けとして)
  3. タグ `v9` を merge の commit に打って push
  4. Release を下書きで作り、prerelease=false・タイトル「zahyou v9」・アセット 11 個・digest を見てから `--latest` で出す。
     出したあと、ノートブックのセル A の 2 つ目の pip の行(`expanded_assets/v9`)で wheel が入ることを確かめる
  5. 公開中の v8 の exe(のコピー、一時の LOCALAPPDATA)で「更新を確認」→「更新する」が v9 に入れ替わり、`zahyou.exe.old` が v9 の起動で消えること
  6. 配布ページ(Nextcloud)の差し替え: `zahyou.exe`・`zahyou_engine.py`・`THIRD-PARTY-NOTICES.md`・マニュアル v4・`はじめにお読みください.txt` は `cat >` で中身を入れ替え、
     `zahyou_v8.ipynb` は中身を v9 のものに入れ替えてから `zahyou_v9.ipynb` に改名する。`LICENSE.txt`・`SHA256SUMS.txt`(zip 用)・インデックスファイルの zip は触らない
     (zip の README のひな形 `dev/make_index_zips.py` は直したが、配布中の zip は作り直さない)。最後に公開 URL からダウンロードして SHA256 を確かめる
  7. wiki のブランチ `ui-standard-terms` を master へ入れて push する

### v9(タグ `v9`。2026-11-17 20:21 JST に公開。ユーザーの指示「競合を解決して, v9まで進めて」)

上の「v9 の準備」の「残り」を、この順に行った。

1. PR #53 が main と競合していた(main に #54・#56 が入ったため)。#53 の commit を含み、競合を解いてある PR #55 を merge commit で main へ入れた
   (`7c8a1cf`)。#53 も merge 済みになった。main の中身は `release-v9` の最後の commit(`5236765`)と同じ(`git diff` が空)。
2. ブランチ `release-v9` と `ui/standard-terms` を消した(origin と手元)。
3. main で wheels ワークフローを動かした(run `44068173700`、4 つの OS・CPU とも success)。wheel 4 つを `%USERPROFILE%\zahyou-wheels-v9` へダウンロードし、
   `make_release_assets.py --wheels` でアセット 11 個を作った。6 つの検査(version・paths・notices・manual・notebook・wheels)が全部 OK、`sha256sum -c` も OK。
   - 公開の前に、Windows の wheel を一時の venv に入れて `dev/test_native.py` を回した(9/9。Rust の解き方と Python の解き方の答えが同じ)。
   - マージのあとのソースで `dev/test_solver_core.py` 46/46、`dev/test_solver_real.py --engine --both` 62/62。
4. タグ `v9` を `7c8a1cf` に打って push(`git ls-remote` は `refs/tags/v9` だけ)。Release を下書きで作り、prerelease=false・タイトル「zahyou v9」・アセット 11 個で、
   digest は SHA256SUMS.txt の 10 個と一致することを確かめた。本文のリンク 21 個は 200(日本語のアンカー 2 つは README の見出しで確かめた)、本文の大文字の SHA256 は
   zahyou.exe の digest と同じ。`--latest` で出し、`releases/latest` は v9 になった。`expanded_assets/v9` も 200。
5. 公開中の v8 の exe(`86d1e160…`)のコピーを一時のフォルダーに置き、一時の LOCALAPPDATA で `--update-check --update-apply` を動かした。
   - 「新しい版があります: v9 (2026-11-17 版 / 14 MB)」(v8 の exe なので古い文言)と出て、SHA256 が一致し、入れ替わった(`zahyou.exe` = `5f97551b…`、`zahyou.exe.old` = v8)。
   - v9 を一時の設定(API キーを空・オフラインのみ)で 1 回起動すると、`zahyou.exe.old` が消えた。起動したその 1 つだけを PID で閉じた。
   - ノートブックのセル A の 2 つ目の pip の行と同じ形(`--no-index --find-links …/expanded_assets/v9`)で、一時の venv に zahyou-native 9.0.0 が入り、import できた。
6. 配布ページを差し替えた。TrueNAS の root(一時 cronjob)で、スクリプトは先に新しいファイルの SHA256 と、今の中身が v8 であることを確かめる。
   - `cat >` で中身を入れ替えたもの: `zahyou.exe`・`zahyou_engine.py`・`THIRD-PARTY-NOTICES.md`・マニュアル v4・`はじめにお読みください.txt`(v9 向け。BOM 付き・CRLF)。
   - `zahyou_v8.ipynb` は中身を v9 のものに `cat >` で入れ替えてから、`mv` で `zahyou_v9.ipynb` にした。
   - inode・所有者(AstroKIT:YoFu)・ACL は前のまま。wheel は配布ページには置かない(セル A の pip の行は GitHub の Release から入れる)。
   - 公開 URL(public.php/webdav)から 6 つをダウンロードして、SHA256 がアセットと同じことを確かめた。`zahyou_v8.ipynb` は 404。
   - 置き場の `_claude-tmp/zahyou-v9-swap` は root で消した(`_claude-tmp` のほかのものには触れていない)。スクリプト・ログ・本文・説明文・SHA256SUMS のバックアップは
     作者の手元の `Documents\claude\zahyou\release-backup\v9-release-20261117\`。
7. wiki のブランチ `ui-standard-terms` を master へ fast-forward で入れて push した(`4c7ca2e`)。公開の wiki に「v9 で変わったこと」が出ることを確かめた。

アセット(`SHA256SUMS.txt`):

```
5f97551b1f77048a0d5aea1303de10efef4a0e8b66a71b54b53f9d4c82050a66  zahyou.exe
a2c4491a51b88aa025c466e7523f28e1191831f09fcc529b3b2869c923039123  zahyou_v9.ipynb
2962b0a65a4a92a9494657aa027bc47fcfd4c2eeb30bfe8d8dc5a4de65becc9b  zahyou_engine.py
ea1c23684b8e67cddddf0afb332d0e7e8bb44001325d02dd10d887e135b187a7  zahyou-manual-v4.pdf
4efc7babf6be215d508636aefa67428a28d1c9977b02d1b580c47b26dd34a3f8  LICENSE.txt
891c046d749baf2cef4efdd778a67dd40658344b7eb38b189530e386276b4a05  THIRD-PARTY-NOTICES.md
f3f9e1eb5a05a726632a4b32d8e420a448b72a4147c231648a849c0697244b2f  zahyou_native-9.0.0-cp39-abi3-macosx_10_12_universal2.macosx_10_12_x86_64.macosx_11_0_arm64.whl
123f638aa04b29b6d20c0f72161c54ab9803c7026662b22c0cd877884633dde1  zahyou_native-9.0.0-cp39-abi3-manylinux_2_28_aarch64.whl
96e60a2677be3224f53e867a6df6ae451e31f44bdab2d2ca58196db6faec7c4b  zahyou_native-9.0.0-cp39-abi3-manylinux_2_28_x86_64.whl
5197113893d0ada4fcc467464b49b6c10a7a7eb471c315580f7b7c3581e0e304  zahyou_native-9.0.0-cp39-abi3-win_amd64.whl
```

- **インデックスファイルの zip も差し替えた**(同じ日の 20:47。ユーザーの指示「配布ページのインデックスファイルも今回の変更を適用して」)。
  - 配布中の `AstrometryData-index-5202/5203/5204.zip` の中の README は 8 月に作ったもので、WSL の設定の説明・「星図データ」「段」のまま、
    データの条件(Gaia の CC BY-NC 3.0 IGO など)も入っていなかった。基本セットの `AstrometryData.zip` は FITS だけで、文の入ったファイルは無いので触っていない。
  - `python dev/make_index_zips.py 5204 5203 5202 --out %USERPROFILE%\zahyou-index-zips-v9` で作り直した(`C:\AstrometryData` から、圧縮レベル 1)。
    中の FITS 144 個は、名前・大きさ・CRC32 とも配布中の zip と同じで、違うのは README だけ。`testzip` も OK。大きさは README の分だけ約 1 KB 増えた
    (配布ページの説明文の 868 MB・1.7 GB・3.4 GB は変わらない)。
  - TrueNAS の root(一時 cronjob)で、3 つの zip と配布ページの `SHA256SUMS.txt`(zip 用)を `cat >` で入れ替えた。スクリプトは先に、新しいファイルの SHA256 と、
    今の中身が 8 月のものであることを確かめる。inode・所有者・ACL は前のまま。公開 URL から 4 つをダウンロードして、SHA256 が同じことを確かめた。

```
# AstrometryData 追加分  sha256  サイズ
e198e0ec5761ded05228222fe3f275ffaf6635d82ade4498bf7d692c2318f93a  AstrometryData-index-5204.zip  910424521
4415ce4fa720ce3017601ddd93ed04c51a0f82cac4c0d7c57dc5777e409a631b  AstrometryData-index-5203.zip  1838276861
d410376cf4c330fcc6f5363ad9bdf35810a657d277d2b596c8d4c35aa0a4cdfe  AstrometryData-index-5202.zip  3661346499
```

- **基本セットの `AstrometryData.zip` にも README を入れた**(同じ日の 21:50。ユーザーの指示「README を入れる」)。
  - 基本セットは 2026-08-16 に作ったもので、FITS 109 個だけ(README も、データの条件も無かった)。スケールごとの zip と同じく
    データの条件・クレジット・使い方を入れた `AstrometryData/README-index-base.txt` を足した。出典は 4100 系(Tycho-2)と 5200 LITE(Gaia DR2 + Tycho-2)
  - 詰め直さず、配布中の zip の後ろに README を足した(`make_index_zips.py --base-from`)。FITS の部分(先頭から 911,354,998 バイト)は
    配布中の zip とバイト単位で同じで、項目の大きさ・圧縮後の大きさ・CRC・位置も同じ。大きさは 911,367,613 → 911,369,519 バイトで、
    説明文などの「869 MB」は変わらない。`testzip` と Windows の tar で 111 項目(フォルダー・FITS 109・README)が読めた
  - 配布ページの `SHA256SUMS.txt` に基本セットも載せた(見出しは「AstrometryData の zip」)。TrueNAS の root で 2 つを `cat >` で入れ替え、
    公開 URL からダウンロードして SHA256 と README を確かめた

```
# AstrometryData の zip  sha256  サイズ
c477d7b5b7aef20347445de700cdf05596b682295ca20f55584ccb33fc5db69d  AstrometryData.zip  911369519
e198e0ec5761ded05228222fe3f275ffaf6635d82ade4498bf7d692c2318f93a  AstrometryData-index-5204.zip  910424521
4415ce4fa720ce3017601ddd93ed04c51a0f82cac4c0d7c57dc5777e409a631b  AstrometryData-index-5203.zip  1838276861
d410376cf4c330fcc6f5363ad9bdf35810a657d277d2b596c8d4c35aa0a4cdfe  AstrometryData-index-5202.zip  3661346499
```
- 次に配るときの注意: v9 から、Release のアセットに wheel 4 つが入る。wheel は手元ではなく main の wheels ワークフローでビルドする(6 節)。
- 後片付け(同じ日。ユーザーの指示「過去の Release の作業フォルダーも消して」): 作者の PC の `%USERPROFILE%` にあった v7・v8 のアセットの
  作業フォルダー 10 個(`zahyou-dist-v7*`・`zahyou-dist-v8`・上の v8 の準備にある `zahyou-dist-v8-prev-20261024` など、約 200 MB)をごみ箱へ移した。
  残したのは v9 の `zahyou-dist-v9` と `zahyou-wheels-v9`。公開したものは GitHub の Release にある。

### v10 の準備(2026-11-28。ユーザーの指示「ドキュメントの方針と同じように, バージョンの番号は整数で v10としてリリースして」)

ブランチ `release-v10`(main の `c8955dc` から)。中身は、v9 のあとに main へ入った変更と、次のバージョン上げ。
- v9 のあとの main の変更で、exe とノートブック版の動きが変わるのは PR #65 だけ:
  白地に黒い星(星図や、明暗を反転した写真)かどうかの判定(`looks_inverted`)が、孤立した飛び抜けて暗い画素につられないようにした。
  HST の画像で、外れ値 1 画素のせいで明暗を反転し、約 100° 離れた答えを出していた。最も暗い画素が孤立した外れ値なら、暗いほうから 10 番目の画素の値で測る。
  手元の画像 6,664 枚で判定が変わるのは HST の 7 枚だけ。手元の画像 682 枚(正しい答えがある 458 枚と、解けないのが正しい 224 枚)で、変わったのは v9 の誤答 2 枚だけ(→ 解けない)
- ほかは文書・コメント・ビルドの整理(#57〜#64。v9 の記録、インデックスファイルの zip の README、基本セットの zip の README、
  使っていない workspace の依存、古い配布フォルダーの記述、コメントの用語)

- **バージョン**: `rs/Cargo.toml` を `10.0.0` に(バージョン名 `v10`)。2 節の表のとおり、次のものを直した。
  - `Cargo.lock`(cargo が更新)、`zahyou_v9.ipynb` → `zahyou_v10.ipynb`(git mv)、`NB_VERSION = "v10"` と `build_nb.py`、`gen_notices.py`
  - 表の 12: `rs/py/Cargo.toml` を 10.0.0 にし、`rs/py/Cargo.lock` と `rs/py/THIRD-PARTY-NOTICES.md` を作り直した
  - README・`dev/make_manual.py`・`dev/README.md` を v10 向けに(v10 で変わったこと・v9 から入れ替える・ノートブックの名前・起動と大きさ)。
    v7・v8 で測った表は、その値のまま残した(v7 の表の断りに v10 を足した)。「起動と大きさ」は v10 の exe で測り直した
  - `app-help.png` を v10 の exe で撮り直し、マニュアル v4 を作り直した(34 ページ)
- **道具**: rustc 1.100.0・cargo 1.100.0(MSYS2)・gcc 16.2.0(v9 と同じ。MSYS2 のパッケージの改訂が Rev1 → Rev2 になり、同梱物の表示の 1 行が変わった)
- **exe**: 4 節の置き換えを付けてビルドした。
  - 14,125,056 バイト、SHA256 `8019fb1a22bf097e3f424110a2d2eaaa8369845317f256568a2df97bd6f62b6e`。作者のホームのパスは 0 か所(`/cargo` 500・`/zahyou` 2)
  - `--engine-check` の version=v10、`--selftest --offline` 25/25
  - `--update-check` は「最新版です (v10)。公開されている最新版 v9 より新しいバージョンを使っています。」
  - 最初の描画まで: DirectX 12 で 0.32〜0.40 秒、OpenGL で 0.20〜0.23 秒(3 回ずつ。README の「起動と大きさ」・マニュアル 3.2)
- **テスト**(4 節の置き換えを付けて): `cargo test --workspace -- --include-ignored --skip live` で **330/330**、`cargo clippy --workspace --all-targets -- -D warnings` 指摘 0、
  `test_make_release_assets.py`(この exe を渡して)36 本通過、`test_tools.py` 17 本通過、`dev/test_solver_core.py` 46/46、`dev/test_robust.py` 40/40、
  `dev/test_solver_real.py --engine --both` 62/62(合わせて 45 分)。利用者の cache.json・gui.json は前後で同じ
- wiki は手元の `zahyou.wiki` のブランチ `release-v10` に v10 向けの直しまでコミットしてある(push していない)
- Release の本文と配布ページの `はじめにお読みください.txt` の下書きは、作者の手元の `Documents\claude\zahyou\release-backup\v10-release-20261128\`
- **残り**(v9 のときと同じ順):
  1. PR #66 を merge commit で main へ。ブランチ `release-v10` を消す
  2. main で wheels ワークフローを動かし、wheel 4 つを `$USERPROFILE/zahyou-wheels-v10` へダウンロードして、`make_release_assets.py --wheels` でアセット 11 個をそろえる
  3. タグ `v10` を merge の commit に打って push
  4. Release を下書きで作り、prerelease=false・タイトル「zahyou v10」・アセット 11 個・digest を見てから `--latest` で出す。`expanded_assets/v10` から wheel が入ることを確かめる
  5. 公開中の v9 の exe(のコピー、一時の LOCALAPPDATA)で「更新を確認」→「更新する」が v10 に入れ替わり、`zahyou.exe.old` が v10 の起動で消えること
  6. 配布ページの差し替え: `zahyou.exe`・`zahyou_engine.py`・`THIRD-PARTY-NOTICES.md`・マニュアル v4・`はじめにお読みください.txt` は `cat >` で中身を入れ替え、
     `zahyou_v9.ipynb` は中身を v10 のものに入れ替えてから `zahyou_v10.ipynb` に改名する。`LICENSE.txt`・`SHA256SUMS.txt`(zip 用)・インデックスファイルの zip は触らない。
     最後に公開 URL からダウンロードして SHA256 を確かめる
  7. wiki のブランチ `release-v10` を master へ入れて push する

### v10(タグ `v10`。2026-11-28 01:17 JST に公開。ユーザーの指示「ドキュメントの方針と同じように, バージョンの番号は整数で v10としてリリースして」)

上の「v10 の準備」の「残り」を、この順に行った。

1. PR #66 を merge commit で main へ入れた(`209143a`)。main の中身はブランチ `release-v10` の最後の commit(`792d4be`)と同じで、exe をビルドしたあと `rs/` は変わっていない
   (exe のビルドのあとの直しは README・マニュアル・この文書だけ)。ブランチ `release-v10` は消した(origin と手元)。
   - 最後の commit(文書だけの直し)の PR の wheels の run は、マージの時点でまだ待ち行列にあった(マージの前に終わるのを待つべきだった)。同じコードの main の run(下の 2)が通ったので、それで確かめた。
     この run はあとで(01:25)失敗になった。macos-universal2 のジョブに GitHub のランナーが割り当てられないまま 15 分で取り消されたもので
     (注記は「The job was not acquired by Runner of type hosted even after multiple attempts」)、コードの失敗ではない。
     中身(tree `7f6df0d`)は main(`209143a`)・タグ `v10` と同じで、その 2 つの run は mac を含めて通っている。
     取り消されたジョブだけを `gh run rerun 46031351849 --failed` で動かし直し、5 つのジョブとも success になった(02:26)
2. main で wheels ワークフローを動かした(run `46031417253`、4 つの OS・CPU とも success)。wheel 4 つを `%USERPROFILE%\zahyou-wheels-v10` へダウンロードし、
   `make_release_assets.py --wheels` でアセット 11 個を作った。6 つの検査が全部 OK、`sha256sum -c` も OK。
   - 公開の前に、Windows の wheel を一時の venv に入れて `dev/test_native.py` を回した(9/9)
3. タグ `v10` を `209143a` に打って push(`git ls-remote` は `refs/tags/v10` だけ)。Release を下書きで作り、prerelease=false・タイトル「zahyou v10」・アセット 11 個で、
   digest は SHA256SUMS.txt の 10 個と一致した。本文のリンク 22 個は 200(1 回目に 3 個が一時的に 503、2 回目は全部 200。README の見出しへのリンク 3 つは見出しが実在する)、
   本文の大文字の SHA256 は zahyou.exe の digest と同じ。`gh api markdown` で HTML に変換して、太字にならずに残る `**` が 0 個であることも確かめた
   (v9 の本文から引き継いだ 6 組が「」や）の隣で閉じて残っていたので、`<strong>` に直した)。`--latest` で出し、`releases/latest` は v10、`expanded_assets/v10` も 200。
4. 公開中の v9 の exe(`5f97551b…`)を一時のフォルダーにダウンロードし、一時の LOCALAPPDATA で `--update-check --update-apply` を動かした。
   - 「新しいバージョンがあります: v10 (2026-11-27 版 / 14 MB)」と出て、SHA256 が一致し、入れ替わった(`zahyou.exe` = `8019fb1a…`、`zahyou.exe.old` = v9)。
     「2026-11-27 版」は Release の公開時刻(UTC)の日付で、日本時間では 11-28
   - v10 を一時の設定(API キーを空・オフラインのみ)で 1 回起動すると、15 秒以内に `zahyou.exe.old` が消えた。起動したその 1 つだけを PID で閉じた。
   - ノートブックのセル A の 2 つ目の pip の行と同じ形(`--no-index --find-links …/expanded_assets/v10`)で、一時の venv に zahyou-native 10.0.0 が入り、import できた。
   - 利用者の cache.json・gui.json は前後で同じ。
5. 配布ページを差し替えた。TrueNAS の root(一時 cronjob)で、スクリプトは先に新しいファイルの SHA256 と、今の中身が v9 であることを確かめる。
   - 1 回目は配布フォルダーの場所が変わっていたため「no dir」で何もせずに止まった(8 節の実体の場所を直した)。今の場所で 2 回目を走らせた。
   - `cat >` で中身を入れ替えたもの: `zahyou.exe`・`zahyou_engine.py`・`THIRD-PARTY-NOTICES.md`・マニュアル v4・`はじめにお読みください.txt`(v10 向け。BOM 付き・CRLF)。
   - `zahyou_v9.ipynb` は中身を v10 のものに `cat >` で入れ替えてから、`mv` で `zahyou_v10.ipynb` にした。
   - inode・所有者(AstroKIT:YoFu)・ACL は前のまま。`LICENSE.txt`・`SHA256SUMS.txt`(zip 用)・インデックスファイルの zip は触っていない。
   - 公開 URL(public.php/webdav)から 6 つをダウンロードして、SHA256 がアセットと同じことを確かめた。`zahyou_v9.ipynb` は 404。
   - 置き場の `_claude-tmp/zahyou-v10-swap` は root で消した(`_claude-tmp` のほかのものには触れていない)。スクリプト・ログ・本文・説明文のバックアップは
     作者の手元の `Documents\claude\zahyou\release-backup\v10-release-20261128\`。
6. wiki のブランチ `release-v10` を master へ fast-forward で入れて push した(`fe65aff`)。公開の wiki に「v10 で変わったこと」が出ることを確かめた。

アセット(`SHA256SUMS.txt`):

```
8019fb1a22bf097e3f424110a2d2eaaa8369845317f256568a2df97bd6f62b6e  zahyou.exe
849e225587990ab49502e467ba05cdeac5a7a8930e5d5f215bae408b970a62f0  zahyou_v10.ipynb
ae65acfecc7802b8ad4fcc6b7922753d5a0249f8d245be6d46c8de30043a8637  zahyou_engine.py
37b931e9516b89240f39b0b8914a0d85ffa0944898d02d8051293b469dd6625c  zahyou-manual-v4.pdf
4efc7babf6be215d508636aefa67428a28d1c9977b02d1b580c47b26dd34a3f8  LICENSE.txt
0edc612956eb44de3e477767dabaa466e8450b6565132cbf3afecdb336f73f94  THIRD-PARTY-NOTICES.md
dbe1eae6d4242246cb8d6dd8d32391ec82d1338c2e40a7a82643c9cd2917a679  zahyou_native-10.0.0-cp39-abi3-macosx_10_12_universal2.macosx_10_12_x86_64.macosx_11_0_arm64.whl
4b8ab0ce12dc5f2593330aedb8bef44394d694814126e09f4ae9c2c96e7bf6d4  zahyou_native-10.0.0-cp39-abi3-manylinux_2_28_aarch64.whl
015eea766a357b5dcbab16e5121a6846c7b68c8f09d2627acd67a6b6522f880b  zahyou_native-10.0.0-cp39-abi3-manylinux_2_28_x86_64.whl
6154757a6d756609b5b6f6c15feedccd32cc85e6394ac24b908ef7965cd772ba  zahyou_native-10.0.0-cp39-abi3-win_amd64.whl
```

### v11 の準備(2026-11-28。ユーザーの指示「造語ではなく一般的な用語になっているか確認し, 問題なければv11として公開して」)

ブランチ `release-v11`(main の `bb98a7e` から)。中身は、v10 のあとに main へ入った変更と、用語の直しと、次のバージョン上げ。
- v10 のあとの main の変更で、exe とノートブック版の動きが変わるのは PR #68 だけ:
  ダーク補正をしていない長時間露出の画像(ホットピクセルが数百個、星より明るく検出される画像)のために、解く前に 3×3 の中央値フィルターを
  かけた画像でも星を検出し、明るい星の多くが入れ替わる画像では、フィルター後の星を先に試す(設計は design-native-solver.md の
  「ホットピクセルの多い画像(2026-11-28)」)。手元の実写で、v10 が解けなかった 269 枚のうち 11 枚が解け、誤答 0。
  v10 が解けていた 572 枚で解けなくなった画像は 0。ほかは v10 の記録(PR #67)
- **用語の確認**(ユーザーの指示): v10 から main までの差分を、観点を分けて(画面・ログの文言 / 文書 / コメントとテスト)洗い出し、
  反論役で確かめた。画面・ログの文言には直すものが無かった。コメント・docstring・設計の文書・PR #68 の本文で、次を直した:
  頂の値 → ピーク値、背景の高さまで下がる → 背景との差がほぼ 0 になる、止める数 → `min_sources`、色の補間 → ベイヤーの補間
  (リポジトリが v10 より前から使う言い方)、この文書の「描かせて」→「HTML に変換して」。あわせて、コマ → 画像・長い露出 → 長時間露出・
  手当て → 対策・前に出る → 明るい順の上位に来る(どれも造語ではないが、同じ説明の中の書き方にそろえた)。commit のメッセージは直していない
- **公開済みの比較が変わらないこと**: README の「ほかのプレートソルバーとの比較」の画像を含む 155 枚(実写 64 枚・形式・星図など。
  benchmark-20261020 の S1 の画像)を、v10 と v11 の解析(`zbench --mode app --via-pipeline`、制限 60 秒)で 1 回ずつ解いた。
  解けたのはどちらも 142 枚で、答えは全部同じ(2″ 以内・スケール 0.1 % 以内)。中央値フィルターの判定が通ったのは 2 枚で、
  どちらもフィルター後の星の 1 回目の試行で同じ答えに解けた。かかった時間の比(v11 / v10)の中央値は 0.999(最大 1.22)
- **追加の処理の時間**(作業用の計測(`median_prep` と `detect_sources`(`min_sources` = 60)を 5 回ずつ測った最速。CPU のほかの重い処理なし): 2015×1001 で 0.026 秒、2704×1536 で 0.052 秒、6000×4000 の合成画像で 0.28 秒。offline.rs と設計の文書の「2 MP で 20 ms ほど、24 MP で 0.2 秒ほど」は、この値に合わせて「0.03 秒ほど・0.3 秒ほど」に直した。上の 155 枚の解法の段階(`stages_s.solve`)の差の中央値は、1 メガ画素未満で 0.009 秒、1〜2.5 メガ画素で 0.023 秒、2.5〜5 メガ画素で 0.060 秒)
- **バージョン**: `rs/Cargo.toml` を `11.0.0` に(バージョン名 `v11`)。2 節の表のとおり、次のものを直した。
  - `Cargo.lock`(cargo が更新)、`zahyou_v10.ipynb` → `zahyou_v11.ipynb`(git mv)、`NB_VERSION = "v11"` と `build_nb.py`、`gen_notices.py`
  - 表の 12: `rs/py/Cargo.toml` を 11.0.0 にし、`rs/py/Cargo.lock` と `rs/py/THIRD-PARTY-NOTICES.md` を作り直した
  - README・`dev/make_manual.py`・`dev/README.md` を v11 向けに(v11 で変わったこと・v10 から入れ替える・ノートブックの名前・起動と大きさ・
    うまくいかないときの表に「中央値フィルターをかけた画像でも解けませんでした」の行、マニュアル 7 章の 2 に中央値フィルターの説明)。
    v7・v8 で測った表は、その値のまま残した。「起動と大きさ」は v11 の exe で測り直した
  - `app-help.png` を v11 の exe で撮り直し、マニュアル v4 を作り直した(34 ページ)
- **道具**: rustc 1.100.0・cargo 1.100.0(MSYS2 の Rev2)・gcc 16.2.0(Rev7)(v10 と同じ)
- **exe**: 4 節の置き換えを付けてビルドした。
  - 14,136,320 バイト、SHA256 `bf39a323adc3fba4b10659aa7327ce42b877b5a1888d03c3467d20f1771d5a26`。作者のホームのパスは 0 か所(`/cargo` 500・`/zahyou` 2)
  - `--engine-check` の version=v11、`--selftest --offline` 25/25
  - `--update-check` は「最新版です (v11)。公開されている最新版 v10 より新しいバージョンを使っています。」
  - 最初の描画まで: DirectX 12 で 0.32〜0.35 秒、OpenGL で 0.20〜0.23 秒(3 回ずつ。README の「起動と大きさ」・マニュアル 3.2)
- **テスト**(4 節の置き換えを付けて): `cargo test --workspace -- --include-ignored --skip live` で **333/333**、`cargo clippy --workspace --all-targets -- -D warnings` 指摘 0、
  `test_make_release_assets.py`(この exe を渡して)36 本通過、`test_tools.py` 17 本通過、`dev/test_solver_core.py` 46/46、`dev/test_robust.py` 43/43、
  `dev/test_solver_real.py --engine --both` 62/62(合わせて 44 分)。利用者の cache.json・gui.json は前後で同じ
- wiki は手元の `zahyou.wiki` のブランチ `release-v11` に v11 向けの直しまでコミットしてある(push していない)
- Release の本文と配布ページの `はじめにお読みください.txt` の下書きは、作者の手元の `Documents\claude\zahyou\release-backup\v11-release-20261128\`
- **v11 の説明の点検**: README・マニュアル・wiki・Release の本文・配布ページの説明の新しい文を、用語と事実の 2 つの観点で読み直し、反論役で確かめた。
  PR #68 と設計の文書で「v10 が解けなかった 269 枚」「v10 が解けていた 572 枚」としていたのは、11-27 の 682 枚を v9 の結果で分けていたためで、
  v9 が誤答していた HST の 2 枚(v10 では答えが出ない)を数え違えていた。v10 の答えは 454 + 116 = 570 枚で、解けなかったのは 271 枚
  (判定が通る 119 枚と新しく解けた 11 枚は変わらない)。設計の文書・PR #68 の本文も直した。ほかに、v10 の時間を「1 秒ほど」→「0.1〜1.3 秒」、
  うまくいかないときの行を「ホットピクセルなど…とみられます」(判定は星像の小さい画像でも通るため)、新しく解けた 11 枚のうち 1 枚は
  astrometry.net 0.98 でも解けること・1 枚はスケールの一致だけで確かめたことを書き分け、「中央値フィルター」の最初の 1 か所に「メディアンフィルター」を添えた
- **残り**(v10 のときと同じ順):
  1. この PR を merge commit で main へ。ブランチ `release-v11` を消す
  2. main で wheels ワークフローを動かし、wheel 4 つを `$USERPROFILE/zahyou-wheels-v11` へダウンロードして、`make_release_assets.py --wheels` でアセット 11 個をそろえる
  3. タグ `v11` を merge の commit に打って push
  4. Release を下書きで作り、prerelease=false・タイトル「zahyou v11」・アセット 11 個・digest を見てから `--latest` で出す。`expanded_assets/v11` から wheel が入ることを確かめる
  5. 公開中の v10 の exe(のコピー、一時の LOCALAPPDATA)で「更新を確認」→「更新する」が v11 に入れ替わり、`zahyou.exe.old` が v11 の起動で消えること
  6. 配布ページの差し替え(v10 と同じ。`zahyou_v10.ipynb` は中身を v11 のものに入れ替えてから `zahyou_v11.ipynb` に改名する)
  7. wiki のブランチ `release-v11` を master へ入れて push する

### v11(タグ `v11`。2026-11-28 21:50 JST に公開。ユーザーの指示「造語ではなく一般的な用語になっているか確認し, 問題なければv11として公開して」)

上の「v11 の準備」の「残り」を、この順に行った。

1. PR #69 を merge commit で main へ入れた(`167b865`)。マージの前に、PR の CI 5 件(collect と wheel 4 つ)が先頭の `837d4ac` で通ったのを確かめた。
   main の中身は `837d4ac` と同じ(tree `dd8766b`)で、exe をビルドしたあと `rs/` は変わっていない(exe のビルドのあとの直しは README・マニュアル・wiki・この文書だけ)。
   ブランチ `release-v11` は消した(origin と手元)。
2. main で wheels ワークフローを動かした(run `46146190190`、4 つの OS・CPU とも success)。wheel 4 つを `%USERPROFILE%\zahyou-wheels-v11` へダウンロードし、
   `make_release_assets.py --wheels` でアセット 11 個を作った。6 つの検査が全部 OK、`sha256sum -c` も OK。
   - 公開の前に、Windows の wheel を一時の venv に入れて `dev/test_native.py` を回した(9/9)
3. タグ `v11` を `167b865` に打って push(v10 と同じ軽量タグ。`git ls-remote` は `refs/tags/v11` だけ)。Release を下書きで作り、prerelease=false・タイトル「zahyou v11」・
   アセット 11 個で、digest は SHA256SUMS.txt の 10 個と一致した。本文のリンク 23 個は有効(README の見出しへのリンク 2 つは、見出しがタグ `v11` の README にある)。
   `gh api markdown` で HTML に変換して、太字にならずに残る `**` が 0 個であることも確かめた。`--latest` で出し、`releases/latest` は v11、`expanded_assets/v11` も 200。
4. 公開中の v10 の exe(`8019fb1a…`)を一時のフォルダーにダウンロードし、一時の LOCALAPPDATA で `--update-check --update-apply` を動かした。
   - 「新しいバージョンがあります: v11 (2026-11-28 版 / 14 MB)」と出て、SHA256 が一致し、入れ替わった(`zahyou.exe` = `bf39a323…`、`zahyou.exe.old` = v10)。
   - v11 を一時の設定(API キーを空・オフラインのみ)で 1 回起動すると、0.5 秒で `zahyou.exe.old` が消えた。起動したその 1 つだけを閉じた。
   - ノートブックのセル A の 2 つ目の pip の行と同じ形(`--no-index --find-links …/expanded_assets/v11`)で、一時の venv に zahyou-native 11.0.0 が入り、import できた。
   - 利用者の cache.json・gui.json は前後で同じ。
5. 配布ページを差し替えた。TrueNAS の root(一時 cronjob)で、スクリプトは先に新しいファイルの SHA256 と、今の中身が v10 であることを確かめる。
   - 差し替えの前に、配布フォルダーの実体と公開共有の PROPFIND の一覧が同じ 12 ファイルであることを確かめた。
   - `cat >` で中身を入れ替えたもの: `zahyou.exe`・`zahyou_engine.py`・`THIRD-PARTY-NOTICES.md`・マニュアル v4・`はじめにお読みください.txt`(v11 向け。BOM 付き・CRLF)。
   - `zahyou_v10.ipynb` は中身を v11 のものに `cat >` で入れ替えてから、`mv` で `zahyou_v11.ipynb` にした。
   - inode・所有者・ACL は前のまま。`LICENSE.txt`・`SHA256SUMS.txt`(zip 用)・インデックスファイルの zip は触っていない。
   - 公開 URL(public.php/webdav)から 6 つをダウンロードして、SHA256 がアセットと同じことを確かめた。`zahyou_v10.ipynb` は 404。
   - 置き場の `_claude-tmp/zahyou-v11-swap` は root で消した(`_claude-tmp` のほかのものには触れていない)。スクリプト・ログ・本文・説明文のバックアップは
     作者の手元の `Documents\claude\zahyou\release-backup\v11-release-20261128\`。
6. wiki のブランチ `release-v11` を master へ fast-forward で入れて push した(`5c8f0e4`)。公開の wiki に「v11 で変わったこと」が出ることを確かめた。

アセット(`SHA256SUMS.txt`):

```
bf39a323adc3fba4b10659aa7327ce42b877b5a1888d03c3467d20f1771d5a26  zahyou.exe
3083662df4c2edd0c1bc54a3f55a4cd8ae096b4b7daa4aba003e1f955138980f  zahyou_v11.ipynb
fd6c1de7cfd39d66e851415a30c550dae3f73c0d31cc27a81c546532e99ec8fa  zahyou_engine.py
735d9433974d656d180df1b3837e95369df20787915669df7dc9dbc9fcaf4387  zahyou-manual-v4.pdf
4efc7babf6be215d508636aefa67428a28d1c9977b02d1b580c47b26dd34a3f8  LICENSE.txt
9473dbf537f4704ba7d330e94bd469879203f8c830b8db89521895f8003ee1b8  THIRD-PARTY-NOTICES.md
d82e554323f486e3d59d3d10a24ccb70dcb9a82f8b766cb13f1d04b751b95ca0  zahyou_native-11.0.0-cp39-abi3-macosx_10_12_universal2.macosx_10_12_x86_64.macosx_11_0_arm64.whl
4f07190eb05ee97493986c747776b0da7c1145a88006d0710fb485a84a4671b8  zahyou_native-11.0.0-cp39-abi3-manylinux_2_28_aarch64.whl
4dc31b7714718e75a08262f0ec18e59398f7a80b61a8dcd5899b71529c5546e9  zahyou_native-11.0.0-cp39-abi3-manylinux_2_28_x86_64.whl
16461f5ac552a9b6b19dc5ce531e85b247657bd85372d2fe42513671151a37a6  zahyou_native-11.0.0-cp39-abi3-win_amd64.whl
```

### v12 の準備(2026-12-15。ユーザーの指示「置いて」「リリースはv12で」= クロスマッチ表は v12 の Release に置く)

- v12 から、クロスマッチ表 `gaia-dr4-g16.zgaia`(2,137,636,640 バイト、SHA256 `1e22341c…2abb`。作り方は [gaia-dr4-local.md](gaia-dr4-local.md))を
  v12 の Release のアセットにする。exe が表をダウンロードする URL は `releases/download/v12/gaia-dr4-g16.zgaia`
  (`rs/crates/zahyou-net/src/gaia_local.rs` の `TABLE_URL`)で、表を作り直すまでは v13 以降の exe もこの URL を使う。
  <strong>v12 の Release は消さない</strong>(消すと v12 以降の exe が表をダウンロードできなくなる)。表を作り直したら新しい版の Release に置き、
  `TABLE_URL`・`TABLE_SIZE`・`TABLE_SHA256` を書き換える(前の版の exe は前の URL を使い続けるので、前の Release も消さない)
- GitHub の Release のアセットは 1 ファイル 2 GiB(2,147,483,648 バイト)までで、表はその少し下。作り直して上限を超えたら、置き方を考え直す
- 2026-12-15 に、v12 の Release を下書きで作り、表だけを先にアップロードした(PR #73 はまだ main に入っていないので、exe などはまだ作れない)。
  下書きは利用者にも更新の確認にも見えない(`releases/latest` は下書きを返さず、β の版の確かめ方 `select_prerelease_update` も下書きを飛ばす)
- 公開のときは、8 節の `gh release create v12 …` の代わりに、この下書きへ 6 節のアセット 11 個を `gh release upload v12 --repo Akashi3060/zahyou …` で足し、
  本文を `gh release edit v12 --notes-file …` で書いてから、`--draft=false --latest` で出す。タグ `v12` は先に main の commit に打って push しておく
  (下書きにはまだタグが無いので、push したタグがそのまま使われる)。出す前の確かめでは、アセットは 12 個(11 個と表)
- `SHA256SUMS.txt` は今までどおり `make_release_assets.py` が作るアセットだけを載せる(表は入れない)。表の SHA256 は Release の本文と exe(`TABLE_SHA256`)に書く
- **v12 の準備の中身**(ユーザーの指示「v12 を公開する」。PR #74、ブランチ `release-v12`(main の `bcbf440` から)):
  - v11 のあとに main へ入った変更で、exe とノートブック版の動きが変わるのは PR #73 だけ(クロスマッチ表・星の固有名・VizieR の切り替え)。
    解析の部分(`zahyou-solver`・`zahyou-index`・`zahyou-wcs`・`zahyou-image`・`dev/solver_*.py`)は v11 から変わっていない。
    ノートブック版の変更は `dev/zahyou_core.py` の VizieR の切り替えだけ
  - **［準備］タブ**: 最初の v12 の exe は `--selftest` が 24/25 で、「部品がウィンドウの中にある: クロスマッチ表をダウンロード」が 1180×780・1000×660 の
    両方で落ちた。クロスマッチ表の枠が左の列(スクロールする)のいちばん下にあり、既定の大きさでは隠れていたため。枠を右の列のログの上へ移した
    (`env_tab.rs` の `env_gaia`)。説明文の「G 16 等までの」と「Gaia」の間に空白が無かった(行の継ぎ目の `\` で消えていた)のも直した
  - **バージョン**: `rs/Cargo.toml`・`rs/py/Cargo.toml` を `12.0.0` に(バージョン名 `v12`)。2 節の表のとおり、`Cargo.lock` 2 つ、
    `zahyou_v11.ipynb` → `zahyou_v12.ipynb`(git mv)、`NB_VERSION = "v12"` と `build_nb.py`、THIRD-PARTY-NOTICES 2 つを直した
    (Cargo.lock の差は zahyou のクレートのバージョンだけ、NOTICES の差はノートブックの名前の 1 行だけ)
  - README・`dev/make_manual.py`・`dev/README.md` を v12 向けに(v12 で変わったこと・［準備］タブのクロスマッチ表の節・v11 から入れ替える・
    ノートブックの名前・起動と大きさ・マニュアル 2.3 の天体名と 2.4 のクロスマッチ表・9.2 の置き場所・付録 B のライセンスの表)。
    マニュアル v4 を作り直した(34 → 35 ページ)
  - 画面写真は `app-prepare`・`app-index`・`app-help` の 3 枚を v12 の exe で撮り直した(ほかの 10 枚は v11 と同じ画面なので変えていない)。
    一覧表の行が増えた分、`shoot_docs.py` の `INDEX_BOX` を 22 pt 下げた
- **道具**: rustc 1.100.1・cargo 1.100.1・gcc 16.2.0(Rev7)(v11 は rustc 1.100.0)
- **exe**: 4 節の置き換えを付けてビルドした。
  - 14,253,568 バイト、SHA256 `980b8bb20ef6b5dbb703ec079aca29c6e7215c1b59b8bcea27eeba59e4036dac`。作者のホームのパスは 0 か所(`/cargo` 500・`/zahyou` 2)
  - `--engine-check` の version=v12、`--selftest --offline` 25/25
  - `--update-check` は「最新版です (v12)。公開されている最新版 v11 より新しいバージョンを使っています。」
  - 最初の描画まで: DirectX 12 で 0.41〜0.42 秒、OpenGL で 0.69〜0.74 秒(3 回ずつ)。v11 の記録(0.32〜0.35・0.20〜0.23)より遅いが、
    同じ日に公開中の v11 の exe を交互に測っても DirectX 12 で 0.41〜0.48 秒・OpenGL で 0.72〜0.76 秒だったので、版ではなく PC の状態による違い
    (描画は「OpenGL 3.3 / NVIDIA 617.42」)。README とマニュアルにそう書いた
- **テスト**(4 節の置き換えを付けて): `cargo test --workspace -- --include-ignored --skip live` で **355/355**(15 分 6 秒)、`cargo clippy --workspace --all-targets -- -D warnings` 指摘 0、
  `test_make_release_assets.py`(この exe を渡して)36 本通過、`test_tools.py` 通過、`dev/test_solver_core.py` 46/46、`dev/test_robust.py` 43/43、
  `dev/test_online_settings.py` 18/18。解析の部分を変えていないので `dev/test_solver_real.py --engine --both`(44 分)は回していない。
  利用者の cache.json・gui.json は前後で同じ
- PR #74 の CI(collect と wheel 4 つ)は通った
- wiki は手元の `zahyou.wiki` のブランチ `release-v12` に v12 向けの直しまでコミットしてある(push していない)
- Release の本文と配布ページの `はじめにお読みください.txt` の下書きは、作者の手元の `Documents\claude\zahyou\release-backup\v12-release-20261215\`
- **残り**(v11 のときと同じ順。Release は下書きがあるので 4 だけ違う):
  1. この PR を merge commit で main へ。ブランチ `release-v12` を消す
  2. main で wheels ワークフローを動かし、wheel 4 つを `$USERPROFILE/zahyou-wheels-v12` へダウンロードして、`make_release_assets.py --wheels` でアセット 11 個をそろえる
  3. タグ `v12` を merge の commit に打って push
  4. 下書きの v12 にアセット 11 個を足し、本文を書き、prerelease=false・タイトル「zahyou v12」・アセット 12 個・digest を見てから `--draft=false --latest` で出す。
     `expanded_assets/v12` から wheel が入ること、exe の［準備］タブの URL から表がダウンロードできること(Range で先頭だけ)を確かめる
  5. 公開中の v11 の exe(のコピー、一時の LOCALAPPDATA)で「更新を確認」→「更新する」が v12 に入れ替わり、`zahyou.exe.old` が v12 の起動で消えること
  6. 配布ページの差し替え(v11 と同じ。`zahyou_v11.ipynb` は中身を v12 のものに入れ替えてから `zahyou_v12.ipynb` に改名する。表は置かない)
  7. wiki のブランチ `release-v12` を master へ入れて push する

### v12(タグ `v12`。2026-12-15 12:09 JST に公開。ユーザーの指示「v12 を公開する」)

上の「v12 の準備」の「残り」を、この順に行った。

1. PR #74 を merge commit で main へ入れた(`be72026`)。マージの前に、PR の CI 5 件(collect と wheel 4 つ)が先頭の `7ae1929` で通ったのを確かめた。
   main の中身は `7ae1929` と同じ(tree `d6c44b7`)で、exe をビルドした `9d5e1ff` から `rs/` は変わっていない(そのあとの直しはこの文書だけ)。
   ブランチ `release-v12` は消した(origin と手元)。
2. main で wheels ワークフローを動かした(run `49451851006`、4 つの OS・CPU とも success)。wheel 4 つを `%USERPROFILE%\zahyou-wheels-v12` へダウンロードし、
   `make_release_assets.py --wheels` でアセット 11 個を作った。6 つの検査が全部 OK、`sha256sum -c` も OK。
   - 公開の前に、Windows の wheel を一時の venv に入れて `dev/test_native.py` を回した(9/9)
3. タグ `v12` を `be72026` に打って push した(v11 と同じ軽量タグ)。
4. 下書きの v12 にアセット 11 個を足した。アセットは表と合わせて 12 個で、digest は SHA256SUMS.txt の 10 個と、表は `TABLE_SHA256` と一致した。
   本文を `gh release edit v12 --notes-file …` で書いた。
   - `gh api markdown` で HTML に変換して、太字にならずに残る `**` が 0 個であることを確かめた。
   - 最初の下書きでは「CC BY-NC 3.0 IGO（https://…/igo/）で配ります…」の URL が後ろの日本語までリンクになっていたので、`[CC BY-NC 3.0 IGO](…)` の形に直した。
   - HTML のリンク 26 個のうち 25 個は 200。`https://nova.astrometry.net/` だけは手元から応答が無かった(タイムアウト。v11 の本文にもある同じリンク)。
   - prerelease=false・タイトル「zahyou v12」を見てから `--draft=false --latest` で出した。`releases/latest` は v12、`expanded_assets/v12` も 200。
   - exe の［準備］タブと同じ URL(`releases/download/v12/gaia-dr4-g16.zgaia`)に Range で先頭 64 バイトを頼むと 206 が返り、
     `Content-Range: bytes 0-63/2137636640`、先頭は `ZGAIADR4`。
5. 公開中の v11 の exe(`bf39a323…`)を一時のフォルダーにダウンロードし、一時の LOCALAPPDATA で `--update-check --update-apply` を動かした。
   - 「新しいバージョンがあります: v12 (2026-12-15 版 / 14 MB)」と出て、SHA256 が一致し、入れ替わった(`zahyou.exe` = `980b8bb2…`、`zahyou.exe.old` = v11)。
   - v12 を一時の設定(API キーを空)で 1 回起動すると、0.5 秒で `zahyou.exe.old` が消えた。起動したその 1 つだけを閉じた。
   - ノートブックのセル A の 2 つ目の pip の行と同じ形(`--no-index --find-links …/expanded_assets/v12`)で、一時の venv に zahyou-native 12.0.0 が入り、import できた。
   - 利用者の cache.json・gui.json は前後で同じ。
6. 配布ページを差し替えた。TrueNAS の root(一時 cronjob)で、スクリプトは先に新しいファイルの SHA256 と、今の中身が v11 であることを確かめる。
   - 差し替えの前に、配布フォルダーの実体と公開共有の PROPFIND の一覧が同じ 12 ファイルであることを確かめた。
   - `cat >` で中身を入れ替えたもの: `zahyou.exe`・`zahyou_engine.py`・`THIRD-PARTY-NOTICES.md`・マニュアル v4・`はじめにお読みください.txt`(v12 向け。BOM 付き・CRLF)。
   - `zahyou_v11.ipynb` は中身を v12 のものに `cat >` で入れ替えてから、`mv` で `zahyou_v12.ipynb` にした。
   - inode・所有者・ACL は前のまま(ノートブックの ACL の違いは `# File:` の名前の行だけ)。`LICENSE.txt`・`SHA256SUMS.txt`(zip 用)・インデックスファイルの zip は触っていない。
     クロスマッチ表は配布ページには置いていない(exe の［準備］タブが GitHub からダウンロードする)。
   - 公開 URL(public.php/webdav)から 6 つと `LICENSE.txt` をダウンロードして、SHA256 がアセットと同じことを確かめた。`zahyou_v11.ipynb` は 404。
     PROPFIND の一覧も、数十秒後には `zahyou_v12.ipynb` に変わった(差し替えの直後は前の名前が残っていた)。
   - 置き場の `_claude-tmp/zahyou-v12-swap` は root で消し、一時 cronjob も消した(`_claude-tmp` のほかのものには触れていない)。スクリプト・ログ・本文・説明文のバックアップは
     作者の手元の `Documents\claude\zahyou\release-backup\v12-release-20261215\`。
7. wiki のブランチ `release-v12` を master へ fast-forward で入れて push した(`b49c28f`)。公開の wiki に「v12 で変わったこと」が出ることを確かめた。

アセット(`SHA256SUMS.txt`。表 `gaia-dr4-g16.zgaia` は入れていない):

```
980b8bb20ef6b5dbb703ec079aca29c6e7215c1b59b8bcea27eeba59e4036dac  zahyou.exe
9dc512ef9813a1b9ed543de646e104b660acf09f8736173640d976abe35dbd1a  zahyou_v12.ipynb
f98b3ec543f3f77e0821f0360ac9cbc02e73d19df8bfdcdf575d0a7646699cfb  zahyou_engine.py
5d4b85ddba541ff85a62c9779a00a08f695967b903a2f316f72429cc2a6cbcc8  zahyou-manual-v4.pdf
4efc7babf6be215d508636aefa67428a28d1c9977b02d1b580c47b26dd34a3f8  LICENSE.txt
4681fa11d618e807c3c22e3805a799ec5b346a97ffd35e12ab0193b91a634314  THIRD-PARTY-NOTICES.md
05fd42a0845bf06640cbc3d2c8021666fe77233a4b6b1429afcb3ec63db3e893  zahyou_native-12.0.0-cp39-abi3-macosx_10_12_universal2.macosx_10_12_x86_64.macosx_11_0_arm64.whl
80ec5b6021815108ee460d061158f54adfd1950e1d7cc1337dc93b9924fb1ad2  zahyou_native-12.0.0-cp39-abi3-manylinux_2_28_aarch64.whl
430263162e994a422fe522f95648a68515234e8e42a50536bc9116b16d37bd46  zahyou_native-12.0.0-cp39-abi3-manylinux_2_28_x86_64.whl
8476a17fcda9ff8aae9bd32b19e8458473193b0fc0d0407bc19e005ee31b9a82  zahyou_native-12.0.0-cp39-abi3-win_amd64.whl
```


### v13 の準備(2026-12-19。ユーザーの指示「zahyouの英語版を出したい。…GUIのみ(jupyterは不要)でいい」→「実装から始める」→「マニュアルに進む」→「v13 の準備に進む」)

画面を英語に切り替えられるようにした(PR #76。クレート `zahyou-i18n` の `tr("日本語", "English")`・`trf!`、下のバーの言語のプルダウン、gui.json の `"lang"`、起動の引数 `--lang ja|en`)。
英語版のマニュアル `zahyou-manual-v4-en.pdf`(`dev/make_manual_en.py`。GUI だけ、30 ページ)と英語の画面写真(`docs/img/en/`、`rs/tools/shoot_docs.py --lang en`)を足した。
`make_release_assets.py` の manual の検査は、日本語版と英語版の両方を作り直してバイト単位で比べる。アセットは英語版のマニュアルが増えて 12 個(クロスマッチ表は v12 の Release に置いたまま)。

- バージョン 13.0.0(ノートブックは `zahyou_v13.ipynb`、wheel も 13.0.0)。同梱物の表示を作り直した
- exe は 4 節の設定(`--remap-path-prefix`)で `rs/target-release` にビルドした: 14,361,600 バイト・`6f3b4476…`、rustc 1.100.1・gcc 16.2.0
- `--first-frame`(各 3 回): DirectX 12 0.38〜0.42 秒・OpenGL(`--glow`)0.26〜0.33 秒。README・両方のマニュアル・wiki の値を直し、大きさの表記を「約 14 MB」に
- 自己診断 日本語 25/25・英語(`--lang en`)25/25。英語では最初、［準備］タブの最後のボタンが最小のウィンドウ(1000×660)からはみ出したので、英語の説明を短くした
- 画面写真は日本語・英語とも v13 の exe で撮り直し、両方の PDF を作り直した(日本語版は表紙の余白を 20 → 12 mm に詰めて 35 ページのまま)

### v13(タグ `v13`。2026-12-19 15:16 JST に公開。ユーザーの指示「v13 を公開する」)

1. PR #76 を merge commit で main へ入れた(`27b5bf9`)。マージの前に、PR の CI 5 件(collect と wheel 4 つ)が先頭の `17f000e` で通ったのを確かめた。
   main の tree は `17f000e` と同じ(`6978621`)。ブランチ `i18n-english` は消した。
2. main で wheels ワークフローを動かした(run `50452028122`、4 つとも success)。`make_release_assets.py --wheels` でアセット 12 個を作り、6 つの検査が全部 OK、`sha256sum -c` も OK。
   - Windows の wheel を一時の venv に入れて `dev/test_native.py` 9/9
   - 公開用の設定で `cargo test --workspace -- --include-ignored --skip live` 356/356。ノートブック版のエンジンのテスト 46/46・43/43・18/18
3. タグ `v13` を `27b5bf9` に打って push し、下書きの Release にアセット 12 個を置いた。digest は SHA256SUMS.txt の 11 個と同じ。
4. 本文を `gh release edit v13 --notes-file …` で書いた(日本語の本文の頭に、English の短い説明を `<details>` で入れた)。`gh api markdown` で `**` の残り 0、
   リンクと画像 28 個は全部 200。`--draft=false --latest` で出した。`releases/latest` は v13、`expanded_assets/v13` も 200。
   表の URL(`releases/download/v12/gaia-dr4-g16.zgaia`)に Range で頼むと 206・`bytes 0-63/2137636640`。
5. 公開中の v12 の exe(`980b8bb2…`)を一時のフォルダーに落とし、一時の LOCALAPPDATA で `--update-check --update-apply`: 「新しいバージョンがあります: v13 (2026-12-19 版 / 14 MB)」、
   SHA256 が一致して入れ替わった。v13 を 1 回起動すると 0.5 秒で `zahyou.exe.old` が消えた。ノートブックの pip の行と同じ形で、一時の venv に zahyou-native 13.0.0 が入った。
6. 配布ページを差し替えた(TrueNAS の root の一時 cronjob 201。スクリプトは先に新しいファイルの SHA256 と、今の中身が v12 であることを確かめる)。
   - `cat >` で中身を入れ替えたもの: `zahyou.exe`・`zahyou_engine.py`・`THIRD-PARTY-NOTICES.md`・マニュアル v4・`はじめにお読みください.txt`(v13 向け)。`zahyou_v12.ipynb` は中身を入れ替えてから `zahyou_v13.ipynb` に `mv`
   - **英語版のマニュアル `zahyou-manual-v4-en.pdf` を足した**(`LICENSE.txt` を `cp -p` した上に中身を書いた。所有者 AstroKIT:YoFu・mode 664・trivial ACL でほかと同じ)
   - inode・所有者・ACL は前のまま。公開 URL から 7 つを落として SHA256 がアセットと同じ、`zahyou_v12.ipynb` は 404。置き場と cronjob は消した
7. wiki のブランチ `release-v13` を master へ fast-forward で入れて push した(`fd83940`)。

アセット(`SHA256SUMS.txt`):

```
6f3b4476e637c032cbdc3bd315dc659c4df624489f2c3f5f13fa127b17f073f1  zahyou.exe
6ea10f177c0c002d384b4cce7c14fffac0ce345a481af0efcede893e2dcf96a9  zahyou_v13.ipynb
fbe80b8b21dfa56b54879673beaf8ee53d4ca930ba7875663f8cfa405138d539  zahyou_engine.py
154a1d97cbdcb3504b940c0eff055cc9f9c48b4878a3de68339fa5bee3e7e508  zahyou-manual-v4.pdf
b4bd49040e734af8531fd1c69a2097e024af8596ed7011db9f3656769159fe29  zahyou-manual-v4-en.pdf
4efc7babf6be215d508636aefa67428a28d1c9977b02d1b580c47b26dd34a3f8  LICENSE.txt
387ba6657b5a15e7c0a184381163ceac753b1b89337e8a068a61359172501c12  THIRD-PARTY-NOTICES.md
fec5fa02f93b1e42d58d4be351df409ce851bd60b0a46649c9236646e36119f7  zahyou_native-13.0.0-cp39-abi3-macosx_10_12_universal2.macosx_10_12_x86_64.macosx_11_0_arm64.whl
cec308e897376e89c3c7a30d9fbaec25877a9a4cdd9555cd4bc60eaae5e3ff0b  zahyou_native-13.0.0-cp39-abi3-manylinux_2_28_aarch64.whl
54512e5e360f63cc46e18d2dbfcf62ea4162ac3e0a678e701de30d6b55a86e6c  zahyou_native-13.0.0-cp39-abi3-manylinux_2_28_x86_64.whl
28907731cd74bf64d81a88542ea86e9474fa92bebb2295c0483de6946386d5b9  zahyou_native-13.0.0-cp39-abi3-win_amd64.whl
```

2026-12-29 にマニュアル 2 つを差し替えた(画面写真だけ。PR #79 で撮り直したもの。文章は全ページ同じ)。上の一覧のうち、次の 2 行が変わった。exe などほかのファイルとタグ `v13` はそのまま。

```
9d41c5c4723c4a0d31661d63f8f7cb4aef2912219de93a8996efec9115272123  zahyou-manual-v4.pdf
82d9d33d761ebc153d62d40012b5d68dd0d7723aa6174651c77d631380be9e57  zahyou-manual-v4-en.pdf
```

- Release: `gh release upload v13 --clobber` で PDF 2 つと `SHA256SUMS.txt` を入れ替え、本文の SHA256 の 2 行を直して、差し替えたことを 1 行足した
- 配布ページ: 同じファイルの中身だけを入れ替えた(inode・所有者・mode は前のまま)。公開 URL から落として SHA256 が一致
