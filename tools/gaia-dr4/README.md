# クロスマッチ表(Gaia DR4)を作る道具

zahyou の［準備］タブでダウンロードする `gaia-dr4-g16.zgaia` を作る Python のスクリプトです。
ふつうに zahyou を使うだけなら要りません(作った表をダウンロードすれば済みます)。表の中身とファイル形式は
[docs/gaia-dr4-local.md](../../docs/gaia-dr4-local.md) にあります。

## 要るもの

- Python 3.11 以上と `numpy`・`scipy`・`pyarrow`・`duckdb`
- 空きが約 1.3 TB あるディスク(ダウンロード約 620 GB と、中間ファイル)
- メモリ 64 GB 以上(ステップ 1 と 4 が数十 GB 使います)
- 時間: ダウンロードが回線しだい(Gaia の配布元は 8 並列で約 70 MB/秒出ました)、作るのは数時間

置き場所は環境変数 `GAIA_DR4_ROOT` で決めます(無ければカレントフォルダーの `gaia-dr4`)。
その下に `raw`(ダウンロード)・`work`(中間ファイル)・`out`(できた表)を作ります。

## 1. ダウンロード

`download.py <名前> <配布元のフォルダーの URL> <MD5 の一覧> [並列数]` で、一覧のファイルを
`raw/<名前>/` へ取ります。書きながら MD5 を計算して一覧の値と比べ、合ったファイルを `raw/<名前>/_verified.txt` に書きます。
止めても、もう一度同じコマンドで続きから取ります。MD5 の一覧は配布元の `_MD5SUM.txt`(UCAC4 は `md5sum.txt`)を先に取っておきます。

| 名前 | 配布元 | 大きさ |
|---|---|---|
| `gaia_source` | `https://cdn.gea.esac.esa.int/Gaia/gdr4/GaiaSource/` | 581 GB |
| `nss_acceleration_astro` | `https://cdn.gea.esac.esa.int/Gaia/gdr4/Non-single_stars/NssAccelerationAstro/` | 1.2 GB |
| `nss_two_body_orbit` | `https://cdn.gea.esac.esa.int/Gaia/gdr4/Non-single_stars/NssTwoBodyOrbit/` | 2.7 GB |
| `dr3_neighbourhood` | `https://cdn.gea.esac.esa.int/Gaia/gdr4/Cross_match/Dr3Neighbourhood/` | 27.8 GB |
| `ucac4_u4b` | `https://vizier.cfa.harvard.edu/VizieR/ftp/cats/I/322A/UCAC4/u4b/` | 8.9 GB |

ほかに 1 本ずつ取るもの(置き場所は `raw/` の下のこの名前):

- `hip_tyc_dr3/Hipparcos2BestNeighbour.csv.gz`・`hip_tyc_dr3/Tycho2tdscMergeBestNeighbour.csv.gz`
  (`https://cdn.gea.esac.esa.int/Gaia/gedr3/cross_match/` の `hipparcos2_best_neighbour/`・`tycho2tdsc_merge_best_neighbour/`)
- `tycho2tdsc_merge/Tycho2tdscMerge.csv.gz`(`https://cdn.gea.esac.esa.int/Gaia/gedr3/dpac_curated_external_catalogues/tycho2tdsc_merge/`)
- `ucac4/u4i/u4hpm.dat`・`ucac4/u4i/zone_stats`・`ucac4/u4i/u4supl.dat`・`ucac4/u4i/u4xtycho`
  (`https://vizier.cfa.harvard.edu/VizieR/ftp/cats/I/322A/UCAC4/u4i/`)
- Gaia と対応付けられなかった星の位置と、Tycho-2 本体に無い TYC のために(`catalogs.py` が読む。どれも VizieR の FTP、
  `https://vizier.cfa.harvard.edu/VizieR/ftp/cats/` の下):
  - `hipparcos/hip2.dat.gz`・`hipparcos/ReadMe_I311`(`I/311/hip2.dat.gz`・`I/311/ReadMe`。Hipparcos の 2007 年版)
  - `hipparcos/hip_main.dat`・`hipparcos/ReadMe_I239`(`I/239/hip_main.dat`・`I/239/ReadMe`。Hipparcos の 1997 年版)
  - `hipparcos/h_dm_com.dat.gz`(`I/239/h_dm_com.dat.gz`。Hipparcos の二重星・多重星の成分ごとの解。HIP の二重星の見直しに使う。
    1,278,916 バイト)
  - `tycho1/tyc_main.dat`(`I/239/tyc_main.dat`。Tycho-1)
  - `tycho2/suppl_1.dat.gz`・`tycho2/suppl_2.dat.gz`・`tycho2/ReadMe`(`I/259/` の同じ名前。Tycho-2 の補遺)
  - `sao/sao.dat.gz`・`sao/ReadMe`(`I/131A/sao.dat.gz`・`I/131A/ReadMe`。SAO。削除された星も B1950 の位置から入れる)
  - `xz/I291/xz80q.dat`・`xz/I291/ReadMe`(`I/291/xz80q.dat`・`I/291/ReadMe`。XZ80Q(Herald 2003)。XZ・ZC の番号と、星ごとの位置・
    SAO・HIP・TYC の番号と、位置の欄が空のレコード(削除・空の番号)を使う)
  - `xz/I201/j2000.dat.gz`・`xz/I201/ReadMe`(`I/201/j2000.dat.gz`・`I/201/ReadMe`。XZ80N(1995 年版)。XZ80Q で黄道から
    離れているので削除された XZ の星の ZC の番号を使う)
- 黄道から離れているので削除された XZ の星(168 個)の位置と SAO の番号: `xz/xz80p/xz80p.zip`(Soma の XZ80P(1999)。もとの配布元 sorry.vse.cz は無くなったので
  Internet Archive に保存されたコピー `http://web.archive.org/web/20070214120358id_/http://sorry.vse.cz:80/~ludek/zakryty/pub/xz80p.zip`。
  2,517,194 バイト)
- XZ に無い ZC の星(297 個)の位置と SAO の番号: `zc/zc.zip`(`https://stjarnhimlen.se/zc/zc.zip`。P. Schlyter が電子化した ZC。
  原本の位置 `ZC1950.DAT` と名前 `ZCNAM.DAT` を使う。413,014 バイト)
- SIMBAD にだけある TYC の名前: リポジトリの `simbad_tyc_extra.csv`(43 番号。Tycho-2/TDSC・その補遺・Tycho-1 のどれにも無いが
  SIMBAD にある TYC の名前と、SIMBAD がその名前で同定している Gaia DR3 の番号・座標。2026-12-14 に SIMBAD の TAP で調べたもの)。
  ダウンロードは要らない

UCAC4 の配布元は 1 本の接続が遅い(数十 KB/秒)ので、並列数を 16 にしてください。

Gaia DR3 の G < 17 の星(DR4 に無い星を見つけるため)は、`download_dr3.py [並列数]` で ESA の Gaia アーカイブ
(TAP の非同期の問い合わせ、`gaiadr3.gaia_source_lite`)から `raw/dr3_g17/` へ取ります(約 1 時間。並列数の既定は 4)。

## 2. 表を作る

```
python stage1_gaia.py        # DR4 から G < 17 の星を抜き出し、0.2° の赤緯帯ごとに分ける
python stage1b_dr3.py        # DR3 の G < 17 の星を DR4 と対応付け、DR4 に無い星を抜き出す
python stage1c_faint.py      # UCAC4 の暗い星の近くにある G ≥ 17 の DR4 の星を抜き出す
python stage2_hiptyc.py      # HIP・TYC → DR3 → DR4(ステップ 1・1b の後)。Gaia に無い星は元の星表の位置
python stage2b_xzsao.py      # XZ・ZC・SAO → Gaia(ステップ 2 の後)。Gaia に無い星は元の星表の位置
python stage3_ucac4.py       # UCAC4 を位置で Gaia とクロスマッチする(ステップ 1・1b・1c の後)
python stage4_assemble.py    # out/gaia-dr4-g16.zgaia と .sha256 を書く
python check_table.py        # できた表を確かめる(全番号がそろっているか・対応付けた星の位置)
```

`stage1_gaia.py --sample` は、取れている一部のファイルだけで試します。
各ステップの出力はバッファリングされるので、ログをファイルに書きながら進み具合を見たいときは `python -u` で動かしてください。

かかった時間(Core Ultra 7 265K・RAM 192 GB、元データは SATA の HDD): ステップ 1 が約 26 分、1b が約 6 分、1c が約 12 分、2 が約 11 分、
2b が約 4 分、3 が約 15 分、4 が 3〜11 分(2 回目からはステップ 1 の出力がメモリに残っていて速い)。

## ライセンス

スクリプト(`*.py`)は zahyou と同じ MIT です。次のものは MIT の対象ではありません。

- `simbad_tyc_extra.csv`: CDS/SIMBAD の値(ODbL。Wenger, M., et al. (2000), *A&AS* **143**, 9。
  This research has made use of the SIMBAD database, operated at CDS, Strasbourg, France.)。Gaia DR3 の番号・座標は
  Credit: ESA/Gaia/DPAC
- できた表(`gaia-dr4-g16.zgaia`): CC BY-NC 3.0 IGO(非営利・出典の表示。<https://creativecommons.org/licenses/by-nc/3.0/igo/>)。
  Gaia DR4・DR3(Credit: ESA/Gaia/DPAC)と Hipparcos・Tycho(Credit: ESA)が CC BY-NC 3.0 IGO なので、表も同じ条件で配ります。
  商用で使うには ESA(data.licences@esa.int)の事前の許可が要ります。出典の一覧と謝辞は表の中の表示
  (`stage4_assemble.py` の `NOTICE`)と `rs/THIRD-PARTY-NOTICES.md` の「クロスマッチ表(Gaia DR4)」にあります。
  VizieR から取った星表は CDS/VizieR(doi:10.26093/cds/vizier)

元データ(`<GAIA_DR4_ROOT>/raw/`)は、それぞれの配布元の条件によります。リポジトリには入れません。
XZ80P(`xz80p.zip`)と ZC の電子化版(`zc.zip`)は利用条件が書かれていないので、番号を星に結び付ける手がかりにだけ使い、
値は表に入れていません。
