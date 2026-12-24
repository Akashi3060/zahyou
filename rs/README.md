# zahyou の Rust 版(rs/)

天体写真から望遠鏡の向き(画像の中心と目標までのずれ)を割り出す zahyou を Rust で作り直したもの。
設計と進み具合は [../docs/rust-port.md](../docs/rust-port.md)、解き方(基準実装の Python 版)は
[../docs/design-native-solver.md](../docs/design-native-solver.md)、インデックスファイルの形式は [../docs/index-format.md](../docs/index-format.md)。

```
crates/zahyou-wcs     座標・TAN/SIP の WCS・フィット・FITS のカード
crates/zahyou-index   インデックスファイル(astrometry.net の index-*.fits)の読み取りと探索(unsafe は mmap の 1 か所だけ)
crates/zahyou-image   画像の読み込み・前処理・星の検出(標準の検出と、解法に渡すディープ検出)
crates/zahyou-solver  解法(quad 法)と、オフライン解析の試行のはしご(solve_offline)
crates/zahyou-plot    図(撮影時の向き・北が上)と PNG
crates/zahyou-net     更新・インデックスファイルのダウンロード・天体名の解決・nova.astrometry.net
app                   画面(eframe/egui)と、画面を出さない入口。exe は zahyou.exe
testdata              Python 基準実装から作った照合用の値(JSON)と、それを作るスクリプト(gen_*.py)
app/testdata          解析の流れ全体(本物の解法つき)を Python の run() と比べる値(gen_run_solver.py)
tools                 同梱物の表示(THIRD-PARTY-NOTICES.md)を作る・ライセンスを確かめるスクリプト
```

## 用意するもの

- MSYS2 の UCRT64 の Rust(`pacman -S mingw-w64-ucrt-x86_64-rust`、1.94 で確かめた。ターゲット `x86_64-pc-windows-gnu`、
  リンカーは UCRT64 の gcc)。**rustup は入れない**(rustup の gnu は MSVCRT 前提で、UCRT64 の gcc と混ぜると壊れる)。
- シェルは Git Bash。最初に `export PATH=/c/msys64/ucrt64/bin:$PATH`。
- テストの一部(照合値の作り直しと Python 側の速さ)には Python 3.13 と numpy・scipy・astropy・matplotlib
  (`%USERPROFILE%\AppData\Local\Programs\Python\Python313\python.exe`。zahyou-net のテストは `ZAHYOU_PYTHON` で変えられる)。
- インデックスファイル `C:\AstrometryData`(index-*.fits)。無ければ、それが要るテストは `SKIP` と出して通す。

## ビルド

```bash
export PATH=/c/msys64/ucrt64/bin:$PATH
cd rs
cargo build --release -p zahyou          # target/release/zahyou.exe(依存はシステムの DLL だけ)
cargo clippy --workspace --all-targets -- -D warnings
```

`CARGO_TARGET_DIR` で置き場所を変えられる(何人かで同時にビルドするときは別々にする)。release は `lto = "fat"`・
`codegen-units = 1` なので 2〜3 分かかる。eframe は 0.33 系(0.36 は Rust 1.95 以上が要る)。

## テスト

```bash
cargo test --workspace                                   # 既定(3 分ほど)
cargo test --workspace -- --ignored --nocapture          # 重いもの・外に問い合わせるもの(15 分ほど)
cargo test -p zahyou run_solver_vs_python -- --nocapture # 解析の流れ全体を本物の解法で Python と比べる(18 場面)
cargo test -p zahyou run_solver_vs_python_all -- --ignored --nocapture   # タイムアウトまで探す 2 場面も込みで 20 場面(1 分ほど)
```

- テストの画像は `$ZAHYOU_TEST_IMAGES/…`(既定はホームフォルダー)か、リポジトリからの相対。リポジトリに無い
  `dev/realcase`・`dev/tcase`(.gitignore)は `ZAHYOU_PY_REPO`(既定 `~/Documents/GitHub/zahyou`)の同じ場所を見る。
  中身(sha256)が照合値を作ったときと違えば SKIP。
- `--ignored` の中身: 解法の全部の合成星野・全部の実写・解けてはいけない画像(タイムアウト 30 秒)と、GitHub の Releases・
  nova.astrometry.net への疎通・インデックスファイルの置き場所への HEAD(読むだけ。画像も星のリストも送らない)。
  外へ問い合わせたくなければ `ZAHYOU_OFFLINE_TESTS=1`(天体名のテストを飛ばす)と `--skip live`。
- 解法のテストの細かい説明と環境変数は [crates/zahyou-solver/tests/README.md](crates/zahyou-solver/tests/README.md)。

### 利用者のファイルを書き換えない

画面・解析は `%LOCALAPPDATA%\zahyou\cache.json`(天体名の座標と機材の画素スケール)と `gui.json`(画面の設定)を
読み書きする。テストや exe を手で動かすときは、一時ファイルへ向けてから動かす:

```bash
T=$(mktemp -d)
export ZAHYOU_CACHE="$T/cache.json" ZAHYOU_SETTINGS="$T/gui.json" LOCALAPPDATA="$T"
```

`--selftest` は gui.json と cache.json の両方を自分で一時ファイルへ向ける(ZAHYOU_SETTINGS・ZAHYOU_CACHE が無いとき。
cache.json は空から始めて終わったら消すので、結果はその PC の記憶によらない。2026-10-17 から。以前は Python 版の自己診断と
同じく cache.json は利用者のものを読み書きしていた)。覚えた値で確かめたいときは ZAHYOU_CACHE に cache.json のコピーを指す。
`--shot`・`--first-frame` は gui.json だけを向ける(**cache.json は向けない**)ので、手で動かすときは上の 3 つを設定する。
思わぬエラーは、設定と同じフォルダーの `errors.log` に残る(docs/rust-port.md 16.3 節)。
テスト `app/tests/selftest_isolation.rs` が、3 つを外した exe の `--selftest` で `%LOCALAPPDATA%\zahyou` ができないことを見る。

## exe の入口

```text
zahyou.exe [--dx12|--glow] [--gpu display|low|high|warp]   画面(既定は DirectX 12・主の画面の GPU。開けなければ
                                              OpenGL → DirectX 12 のソフトウェア描画 WARP の順に開き直す)
zahyou.exe --selftest <画像> [--offline|--online] [--out f]   自己診断(解析を 2 回 + 画面の項目。25 項目)
zahyou.exe --shot <png> [--tab run|env|help] [--run] [--blind] [--image p] [--out-tab orig|northup|log]
           [--dark|--light] [--size WxH] [--left-end]   画面を自分で撮って閉じる(--left-end は［解析］の左の列を
                                              いちばん下 = API キーの欄まで送って撮る)
zahyou.exe --bench [--out f.json]             解析の段階ごとの速さ(ZAHYOU_BENCH_IMAGES に ; 区切りで画像)
zahyou.exe --bench-gui [<画像>] [--out f]     画面まわりの速さ
zahyou.exe --bench-ui <画像> [--glow|--dx12] [--gpu …] [--mem lean|perf] [--no-vsync] [--cycles N] [--out f.json]
                                              描画方式のベンチマーク(本物のウィンドウで図を自動で動かす。docs/rust-port.md 9 節)
zahyou.exe --engine-check / --update-check [--out f]
zahyou.exe --exercise [--seconds 45] [--runs 8] [--seed 1] [--index-dir d] [--out f]
                                              でたらめな操作を続けて、異常終了と固まりを探す(docs/rust-port.md 16.4 節)
隠し: --debug-lose-gpu N(N フレーム目で GPU を失わせる。開き直しの試験)・
      --debug-wcs <.wcs>(オフライン解析の代わりにその WCS を解にする)・--first-frame <txt>・--no-startup-checks・
      --mem lean|perf・--no-vsync・--no-hw(OpenGL をハードウェア支援なしで開く)・--render-step N(開き直しが自分で付ける)
```

exe は windows サブシステムなので、結果はコンソールに出ないことがある。`--out` のファイルを見る。

- **オンライン解析の API キー**: ［解析］の「API キー」の欄(gui.json の `api_key`)。初めは作者の既定のキー
  (環境変数 ASTROMETRY_API_KEY があればそちら)が入っている。そのため「自動」は、ネットがあれば nova.astrometry.net に
  星の位置を送る(解けなければ・星が 0 個なら画像ファイルも。v6 の exe は画像を送らず、同梱の astroquery 0.4.10 が photutils で
  数え直した星の位置を送っていた。docs/release-v7.md の 2026-10-19 の記録)。どちらも request-json に `publicly_visible: "n"`(公開しない)を付ける
  (`zahyou_net::nova::PUBLICLY_VISIBLE`。2026-10-16 の決定。それでも nova の一覧や画像ファイルからは完全には隠れない場合があるので、
  利用者向けの文書には「送ったものは第三者に見られることがある」と書いた)。`--shot --run` で撮るときや試しに解かせるときに外へ送りたくなければ、
  一時の gui.json の `"solve"` を `"オフラインのみ"` にするか、`"api_key": ""` を書いておく。`--selftest --offline` は送らない。
- バージョン名は `Cargo.toml` の `[workspace.package] version` だけで決まる(`v` を付けて末尾の 0 の部分を省いたものが画面・ログ・
  更新の確認・exe の ProductVersion のバージョン名。8.0.0 → `v8`、8.0.0-beta.1 → `v8-beta.1`。`app/build.rs` の `version_label`。
  バージョン名は v7・v8 のような整数の形にする(2026-10-24 の決定。バージョンを上げるときはメジャーバージョンを上げる。docs/release-v7.md 2 節))。`-beta.N` などのプレリリースのバージョンはウィンドウのタイトル・起動のログ・［使い方］に「β版」と添え、更新の確認は
  GitHub のプレリリースも含めて同じメジャーバージョン(v8 なら v8)の新しいものを探す。`-dev` で終わるバージョンは更新を確かめない。

## 照合値を作り直す(Python 基準実装 = リポジトリの dev/)

```bash
PY=~/AppData/Local/Programs/Python/Python313/python.exe
$PY -B testdata/gen_wcs.py ; $PY -B testdata/gen_index.py ; $PY -B testdata/gen_image.py
$PY -B testdata/gen_plot.py ; $PY -B testdata/gen_net.py ; $PY -B testdata/gen_pipeline.py
$PY -B testdata/gen_solver.py                 # 合成 6〜7 分・実写 10 分ほど
$PY -B app/testdata/gen_run_solver.py         # run() を本物の解法で 20 場面(3 分ほど。焦点距離の書き違いの場面が 2 分)
```

どれも利用者のファイルには触れない(cache.json は一時ファイル)。作り直したら `git diff` で変わった値を確かめる。
`gen_net.py` は nova へ送る要求を Python 版の `solve_online` から記録するので、Python 版が `publicly_visible='n'`(公開しない)を
送っていなければ値を作らずに止まる(Rust 版は必ず付けるので。Python 版のリポジトリは環境変数 ZAHYOU_PY_REPO で変えられる)。

`gen_net.py` は `dev/` のほかに、v6 と試作版の Python の画面 `gui/`(`zahyou_env.py`・`zahyou_update.py`)も基準として読む。
`gui/` は 7.0.0 の準備でリポジトリから消したので、作り直すときは `gui/` が残っている commit `0b73d36`(旧タグ v7.0.0-beta.2。main の歴史にある)の木を出して指す
(`git worktree add --detach <置き場所> 0b73d36` → `ZAHYOU_PY_REPO=<置き場所>`)。ソースの注釈にある「Python 版の `gui/…`」も、
その木のファイルのこと(`git show 0b73d36:gui/zahyou_gui.py`)。

## 速さのベンチマーク

```bash
cargo build --release -p zahyou && ZAHYOU_CACHE=... target/release/zahyou.exe --bench --out rust.json
$PY -B testdata/bench_pipeline.py             # Python 側(解析の段階ごと)
cargo run --release -p zahyou-solver --example bench_solver -- --out rust.json --python py.json
$PY -B testdata/bench_solver.py --out py.json # Python 側(解法。同じ星・同じ条件)
cargo run --release -p zahyou-image --example bench_image   # 画像の読み込み・前処理・検出
```

Python と比べるときは、同じマシンで、ほかの重い処理(ビルドなど)が動いていないときに測る。

## 同梱物の表示とライセンス

```bash
python tools/check_licenses.py                # 依存のライセンスが許可リストの中か(GPL・LGPL・MPL などは失敗)
python tools/gen_notices.py --check           # THIRD-PARTY-NOTICES.md が依存と合っているか(古ければ 1)
python tools/gen_notices.py                   # 作り直す(Cargo.lock か Rust・gcc の版が変わったら)
python -B tools/test_tools.py
```

THIRD-PARTY-NOTICES.md は exe に埋め込んで、［使い方］タブから読める。

## 約束

- 自分で書く `unsafe` は `zahyou-index` の mmap だけ。ほかの crate は `#![forbid(unsafe_code)]`。
  mmap するのは Windows だけ(使っている間の書き換えを、共有モードで OS が止めてくれるのは Windows だけなので。同じプロセスの
  ダウンロードも止められる)。
  ほかの OS ではインデックスの表を開かず、`zahyou-index` も `forbid` になる。
- 壊れた入力で panic しない(テストで切り詰めたファイル・壊したヘッダー・壊したインデックスを読ませる)。
- コメントは日本語。外部のクレートは許容型のライセンスだけ。C のライブラリへの FFI は入れない。
