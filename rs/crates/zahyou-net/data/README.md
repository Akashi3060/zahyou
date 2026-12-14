# データの出典と条件

このフォルダーのデータは、zahyou の MIT ライセンスの対象ではありません。それぞれの出典の条件によります。

## `iau-star-names.tsv`

IAU が承認した星の固有名(675 個)と、その星の符号・星表番号・座標の一覧です。`zahyou.exe` に埋め込みます(`src/star_names.rs`)。

- 名前と承認日: IAU Working Group on Star Names (WGSN), "IAU Catalog of Star Names"(2026-11-30 承認分まで。
  2026-12-15 に <https://exopla.net/star-names/modern-iau-star-names/> から取得)。
  WGSN は、名前そのものは public domain で、著作権や知的財産の対象ではないとしています
- 符号・星表番号・SIMBAD での名前・座標(ICRS、元期 J2000): CDS/SIMBAD(Wenger, M., et al. (2000), *A&AS* **143**, 9)。
  SIMBAD の値は ODbL で提供されています。
  This research has made use of the SIMBAD database, operated at CDS, Strasbourg, France.
- 座標の多くは、SIMBAD を通じて Gaia(Credit: ESA/Gaia/DPAC)と Hipparcos(Credit: ESA)の値です
  (どちらも CC BY-NC 3.0 IGO)

カタカナの書き方は入れていません。
