"""できた表を確かめる。
- 形式: 各セクションの長さ・セルの並び(赤緯帯 → セル → 赤経の順)・星表番号が指す星の番号が範囲内か・位置の出典の一覧
- 番号: HIP(Hipparcos 1997 年版の全番号)・TYC(Tycho-2/TDSC・補遺 1・2・Tycho-1 の全番号)・UCAC4(全星)・
  SAO(削除された星を含む全番号)・XZ(I/291 の全番号)・ZC(1〜3539)が全部、星を指すか(位置のデータが無い XZ は空のレコードだけ)
- 中身: 星表番号ごとに、元の星表の位置を J2017.5 に換算したものと、表の星の位置の差を、位置の出典ごとに数える
  (UCAC4 は、表の星を表の固有運動で UCAC4 の平均元期に換算して比べた差と、小さい方。ステップ 3 の pass 2 の星のため。
   TYC は Tycho-2 に固有運動がある星と無い星を分ける。HIP は Hipparcos の 2007 年版の位置と比べる。
   XZ・ZC は Occult の XZ80Q の位置(J2000)、SAO は SAO の位置(J2000)と、表の星を J2000 に換算して比べる。
   XZ に無い ZC は ZC の原本の位置(元期 1950)と、表の星を 1950 に換算して比べる)
  python check_table.py [表のパス] [--n サンプル数]"""
import argparse
import sys

import numpy as np

import catalogs
import zgaia as Z
from astro import propagate
from common import GAIA_EPOCH, OUT, RAW, duck, posix
from stage2_hiptyc import simbad_tyc


def sep_arcsec(ra1, de1, ra2, de2):
    """角距離 [″]。arccos だと 3 mas より小さい差が 0 になるので haversine で。"""
    r1, d1, r2, d2 = map(np.radians, (ra1, de1, ra2, de2))
    h = np.sin((d2 - d1) / 2) ** 2 + np.cos(d1) * np.cos(d2) * np.sin((r2 - r1) / 2) ** 2
    return np.degrees(2 * np.arcsin(np.sqrt(np.clip(h, 0, 1)))) * 3600


def report(name, s):
    s = np.asarray(s)
    if not len(s):
        print(f"  {name}: 0 件")
        return
    print(f"  {name}: {len(s):,} 件、差の中央値 {np.median(s) * 1000:.0f} mas、90% {np.percentile(s, 90) * 1000:.0f}、"
          f"99% {np.percentile(s, 99) * 1000:.0f}、最大 {s.max():.2f}″、1″ 超 {(s > 1).sum():,}")


def by_source(name, s, codes):
    for k, v in Z.SRC.items():
        m = codes == v
        if m.any():
            report(f"{name}({Z.SRC_LABEL[k]} の位置の星)", s[m])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("path", nargs="?", default=str(OUT / "gaia-dr4-g16.zgaia"))
    ap.add_argument("--n", type=int, default=200_000)
    args = ap.parse_args()
    r = Z.Reader(args.path)
    a = r.a
    bad = []
    print(f"{args.path}: 星 {r.n_stars:,}、セル {r.n_cells:,}、HIP の上限 {r.hip_len - 1:,}、TYC {r.n_tyc:,}、UCAC4 {r.ucac_total:,}、"
          f"SAO の上限 {r.sao_len - 1:,}、XZ の上限 {r.xz_len - 1:,}、ZC の上限 {r.zc_len - 1:,}、元期 {r.epoch}、G ≤ {r.gmax}、{r.build}")

    # ---- 形式
    if int(a["band_first_cell"][-1]) != r.n_cells:
        bad.append("赤緯帯の最後のセルが合わない")
    cs = a["cell_start"]
    if cs[0] != 0 or cs[-1] != r.n_stars or np.any(np.diff(cs.astype(np.int64)) < 0):
        bad.append("cell_start が並んでいない")
    first = a["band_first_cell"].astype(np.int64)
    cell = Z.cell_of(a["ra"] / 3.6e6, a["dec"] / 3.6e6, first)
    want = np.repeat(np.arange(r.n_cells), np.diff(cs.astype(np.int64)))
    nwrong = int((cell != want).sum())
    if nwrong:
        bad.append(f"セルの外にある星 {nwrong:,}")
    for k, n in (("hip_idx", r.hip_len), ("tyc_idx", r.n_tyc), ("ucac_idx", r.ucac_total), ("sao_idx", r.sao_len),
                 ("xz_idx", r.xz_len), ("zc_idx", r.zc_len)):
        v = a[k]
        used = v[(v != Z.NONE) & (v != Z.EMPTY)]
        if len(used) and int(used.max()) >= r.n_stars:
            bad.append(f"{k} が星の数を超える")
        print(f"  {k}: {len(used):,} / {n:,} が星を指す")
    if np.any(np.diff(a["tyc_key"].astype(np.int64)) <= 0):
        bad.append("tyc_key が昇順でない")
    g = a["gmag"]
    ai = a["alt_idx"].astype(np.int64)
    if len(ai) and (np.any(np.diff(ai) <= 0) or ai.max() >= r.n_stars):
        bad.append("alt_idx が昇順でないか、星の数を超える")
    not4 = (g & Z.NOT_DR4) != 0
    if int(not4.sum()) != len(ai) or (len(ai) and not np.all(not4[ai])):
        bad.append("NOT_DR4 のビットの星と alt_idx が合わない")
    if np.any(a["alt_src"] == 0) or np.any(a["alt_src"] >= len(Z.SRC)):
        bad.append("alt_src の値がおかしい")
    code = np.zeros(r.n_stars, np.int8)
    code[ai] = a["alt_src"]
    gaia = code <= Z.SRC["dr3"]
    gm = (g & Z.G_NONE).astype(np.float64) / 1000 - Z.MAG_OFFSET
    print("  星の位置の出典: " + "、".join(f"{Z.SRC_LABEL[k]} {int((code == v).sum()):,}" for k, v in Z.SRC.items()))
    print(f"  G > {r.gmax} の Gaia の星 {int((gaia & (gm > r.gmax) & ((g & Z.G_NONE) != Z.G_NONE)).sum()):,}(星表番号から指される星)")

    # ---- 番号がそろっているか
    h1 = catalogs.hip_main()
    hip_all = np.unique(h1["hip"])
    hi = np.full(len(hip_all), Z.NONE, np.int64)
    ok = hip_all < r.hip_len
    hi[ok] = a["hip_idx"][hip_all[ok]]
    print(f"  HIP(1997 年版の全番号 {len(hip_all):,})のうち星を指さない {int((hi == Z.NONE).sum()):,}、"
          f"表の HIP のうち 1997 年版に無い {int(((a['hip_idx'] != Z.NONE).sum()) - (hi != Z.NONE).sum()):,}")
    if (hi == Z.NONE).any():
        bad.append("星を指さない HIP がある")
    con = duck()
    m = con.execute(f"""SELECT CAST(tyc1 AS INTEGER) t1, CAST(tyc2 AS INTEGER) t2, CAST(tyc3 AS INTEGER) t3,
        TRY_CAST(hip AS INTEGER) hip,
        coalesce(TRY_CAST(ra_mdeg AS DOUBLE), CAST(ra AS DOUBLE)) ra, coalesce(TRY_CAST(de_mdeg AS DOUBLE), CAST(dec AS DOUBLE)) de,
        CASE WHEN TRY_CAST(ra_mdeg AS DOUBLE) IS NULL THEN 1990 + coalesce(TRY_CAST(ep_ra1990 AS DOUBLE), 1.25) ELSE 2000 END ep,
        coalesce(TRY_CAST(pm_ra AS DOUBLE), 0) pmra, coalesce(TRY_CAST(pm_de AS DOUBLE), 0) pmde,
        TRY_CAST(pm_ra AS DOUBLE) IS NOT NULL has_pm
        FROM read_csv('{posix(RAW / "tycho2tdsc_merge" / "Tycho2tdscMerge.csv.gz")}', comment = '#', header = true, all_varchar = true)
    """).fetchnumpy()
    key = Z.tyc_key(m["t1"], m["t2"], m["t3"]).astype(np.int64)
    univ = [key]
    for d in (catalogs.tycho2_suppl(1), catalogs.tycho2_suppl(2), catalogs.tycho1(), simbad_tyc()):
        univ.append(Z.tyc_key(d["tyc1"], d["tyc2"], d["tyc3"]).astype(np.int64))
    univ = np.unique(np.concatenate(univ))
    tk = a["tyc_key"].astype(np.int64)
    print(f"  TYC(Tycho-2/TDSC・補遺・Tycho-1・SIMBAD にだけある名前の全番号 {len(univ):,})のうち表に無い "
          f"{int((~np.isin(univ, tk)).sum()):,}、"
          f"表の TYC のうちそのどれにも無い {int((~np.isin(tk, univ)).sum()):,}")
    if (~np.isin(univ, tk)).any():
        bad.append("表に無い TYC がある")
    if (a["ucac_idx"] == Z.NONE).any():
        bad.append("星を指さない UCAC4 がある")
    X = catalogs.xz_occult()
    S = catalogs.sao(deleted=True)
    E = catalogs.xz80q_empty()
    N = catalogs.xz80n()
    P = catalogs.xz80p()
    Q = catalogs.zc_robertson()
    lk = E["xz"][E["kind"] == "L"]
    XP = {k: v[np.isin(P["xz"], lk)] for k, v in P.items()}
    xz_all = np.union1d(X["xz"], E["xz"])
    xz_empty = E["xz"][E["kind"] == "E"]
    zc_all = np.arange(1, catalogs.ZC_N + 1)
    zc_empty = np.array([], np.int64)
    zc_orig = np.setdiff1d(zc_all, np.union1d(X["zc"][X["zc"] > 0], N["zc"][N["zc"] > 0]))
    for name, sec, nums, empty in (("SAO", "sao_idx", S["sao"], np.array([], np.int64)), ("XZ", "xz_idx", xz_all, xz_empty),
                                   ("ZC", "zc_idx", zc_all, zc_empty)):
        v = a[sec]
        ok = nums < len(v)
        val = np.full(len(nums), Z.NONE, np.int64)
        val[ok] = v[nums[ok]]
        should = np.isin(nums, empty)
        miss = int(((val == Z.NONE) | ((val == Z.EMPTY) & ~should)).sum())
        wrong = int(((val != Z.EMPTY) & should).sum())
        idx = np.nonzero(v != Z.NONE)[0]
        extra = int((~np.isin(idx, nums)).sum())
        print(f"  {name}(全番号 {len(nums):,}): 星を指す {int(((val != Z.NONE) & (val != Z.EMPTY)).sum()):,}、"
              f"位置のデータが無い番号 {int((val == Z.EMPTY).sum()):,}(元の星表から数えると {len(empty):,})、"
              f"星を指さない {miss:,}、位置のデータの有無が違う {wrong:,}、表の {name} のうち元の星表に無い {extra:,}")
        if miss or extra or wrong:
            bad.append(f"{name} の番号がそろっていない")

    rng = np.random.default_rng(20261214)

    # ---- UCAC4: 元の位置を UCAC4 の固有運動で J2017.5 に換算して比べる。表の星を UCAC4 の平均元期に換算した差と小さい方
    import stage3_ucac4 as s3
    s3.HPM = s3.load_hpm()
    zs = a["ucac_zone_start"].astype(np.int64)
    used = np.nonzero(a["ucac_idx"] != Z.NONE)[0]
    pick = np.sort(rng.choice(used, min(args.n, len(used)), replace=False))
    zone = np.searchsorted(zs, pick, side="right")
    seps, gaps, codes = [], [], []
    for z in np.unique(zone):
        u = np.fromfile(RAW / "ucac4_u4b" / f"z{z:03d}", dtype=s3.U4)
        rows = pick[zone == z] - zs[z - 1]
        uu = u[rows]
        ra0, de0, pmra, pmde = s3.ucac_pm(uu)
        ra, de = propagate(ra0, de0, pmra, pmde, GAIA_EPOCH - 2000.0)
        idx = a["ucac_idx"][pick[zone == z]]
        s1 = sep_arcsec(ra, de, a["ra"][idx] / 3.6e6, a["dec"][idx] / 3.6e6)
        ep = 1900 + (uu["cepra"].astype(np.float64) + uu["cepdc"].astype(np.float64)) / 200.0
        rc, dc = propagate(ra0, de0, pmra, pmde, ep - 2000.0)
        tp = [np.where(a[k][idx] == Z.PM_NONE, 0, a[k][idx]).astype(np.float64) for k in ("pmra", "pmdec")]
        tr, td = propagate(a["ra"][idx] / 3.6e6, a["dec"][idx] / 3.6e6, tp[0], tp[1], ep - GAIA_EPOCH)
        seps.append(np.minimum(s1, sep_arcsec(rc, dc, tr, td)))
        mm = np.where(uu["magm"] >= 20000, np.nan, uu["magm"] / 1000)
        gaps.append(np.where(gaia[idx], gm[idx] - mm, np.nan))
        codes.append(code[idx])
    s = np.concatenate(seps)
    by_source("UCAC4(サンプル)", s, np.concatenate(codes))
    d = np.concatenate(gaps)
    d = d[~np.isnan(d)]
    print(f"    Gaia の星の G - magm: 中央値 {np.median(d):+.2f}、1-99% {np.percentile(d, 1):+.2f}..{np.percentile(d, 99):+.2f}")
    sg = s[np.concatenate(codes) <= Z.SRC["dr3"]]
    if np.percentile(sg, 99) > 1.5:
        bad.append("UCAC4(Gaia の位置の星)の 99% が 1.5″ を超える")

    # ---- TYC: Tycho-2/TDSC の位置を J2017.5 に換算して比べる
    ra, de = propagate(m["ra"], m["de"], m["pmra"], m["pmde"], GAIA_EPOCH - m["ep"])
    j = np.minimum(np.searchsorted(tk, key), len(tk) - 1)
    hit = tk[j] == key
    idx = a["tyc_idx"][j[hit]]
    st = sep_arcsec(ra[hit], de[hit], a["ra"][idx] / 3.6e6, a["dec"][idx] / 3.6e6)
    print(f"  Tycho-2/TDSC {len(key):,} 行のうち表にある {int(hit.sum()):,}")
    has_pm = np.asarray(m["has_pm"], bool)[hit]
    by_source("TYC(Tycho-2 に固有運動あり)", st[has_pm], code[idx][has_pm])
    by_source("TYC(Tycho-2 に固有運動なし = 観測元期のまま比べるので参考)", st[~has_pm], code[idx][~has_pm])

    # ---- HIP: Hipparcos の 2007 年版の位置を J2017.5 に換算して比べる
    h2 = catalogs.hip2()
    ra, de = propagate(h2["ra"], h2["dec"], h2["pmra"], h2["pmdec"], GAIA_EPOCH - catalogs.EPOCH)
    hidx = a["hip_idx"][h2["hip"]]
    sh = sep_arcsec(ra, de, a["ra"][hidx] / 3.6e6, a["dec"][hidx] / 3.6e6)
    by_source("HIP(Hipparcos 2007 年版と比べる)", sh, code[hidx])

    # ---- XZ・ZC・SAO: 表の星を J2000 に換算して、元の星表の J2000 の位置と比べる
    def back2000(idx):
        tp = [np.where(a[k][idx] == Z.PM_NONE, 0, a[k][idx]).astype(np.float64) for k in ("pmra", "pmdec")]
        return propagate(a["ra"][idx] / 3.6e6, a["dec"][idx] / 3.6e6, tp[0], tp[1], 2000.0 - GAIA_EPOCH)

    for name, sec, nums, ra0, de0 in (("XZ(Occult の XZ80Q と比べる)", "xz_idx", X["xz"], X["ra"], X["dec"]),
                                      ("XZ(黄道から離れていて削除された星。XZ80P と比べる)", "xz_idx", XP["xz"], XP["ra"],
                                       XP["dec"]),
                                      ("ZC(Occult の XZ80Q と比べる)", "zc_idx", X["zc"][X["zc"] > 0], X["ra"][X["zc"] > 0],
                                       X["dec"][X["zc"] > 0]),
                                      ("SAO(SAO と比べる。削除された星は B1950 から変換した位置)", "sao_idx", S["sao"], S["ra"],
                                       S["dec"])):
        idx = a[sec][nums].astype(np.int64)
        ra, de = back2000(idx)
        by_source(name, sep_arcsec(ra0, de0, ra, de), code[idx])

    # ZC の原本だけにある ZC: 表の星を 1950 に換算して、原本の位置(元期 1950)と比べる
    idx = a["zc_idx"][zc_orig].astype(np.int64)
    tp = [np.where(a[k][idx] == Z.PM_NONE, 0, a[k][idx]).astype(np.float64) for k in ("pmra", "pmdec")]
    ra, de = propagate(a["ra"][idx] / 3.6e6, a["dec"][idx] / 3.6e6, tp[0], tp[1], catalogs.ZC_EPOCH - GAIA_EPOCH)
    qi = zc_orig - 1
    sz = sep_arcsec(Q["ra"][qi], Q["dec"][qi], ra, de)
    by_source(f"ZC(XZ に無い {len(zc_orig):,} 番号。ZC の原本の位置(元期 1950)と比べる)", sz, code[idx])
    if len(sz) and sz.max() > 3.0:
        bad.append("XZ に無い ZC の星が ZC の原本の位置から 3″ より離れている")
    g = np.isin(code[idx], [Z.SRC["dr4"], Z.SRC["dr3"]])
    d = (gm[idx] - Q["mag"][qi])[g]
    if len(d):
        print(f"    Gaia の星の G - ZC の等級: 中央値 {np.median(d):+.2f}、範囲 {d.min():+.2f}..{d.max():+.2f}")
    used = a["zc_idx"][np.setdiff1d(zc_all, zc_orig)]
    dupe = np.intersect1d(idx, used)
    print(f"    ほかの ZC 番号と同じ星を指す {len(dupe):,}、XZ に無い ZC どうしで同じ星 {len(idx) - len(np.unique(idx)):,}")
    if len(dupe) or len(idx) != len(np.unique(idx)):
        bad.append("XZ に無い ZC がほかの ZC と同じ星を指している")

    if bad:
        print("問題:", *bad, sep="\n  ")
        sys.exit(1)
    print("形式の問題なし")


if __name__ == "__main__":
    main()
