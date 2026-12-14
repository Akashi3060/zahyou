"""ステップ 4: ステップ 1〜3 の結果から zahyou のクロスマッチ表を組み立てる(ファイル形式は zgaia.py)。
HIP・TYC・UCAC4・SAO・XZ・ZC の星表番号は全部(ZC は XZ80Q に載っている番号)、表のどれかの星を指す。星の位置は Gaia DR4、
DR4 に無ければ Gaia DR3、Gaia に無ければ元の星表(HIP は Hipparcos、TYC は Tycho-2/TDSC・補遺・Tycho-1、UCAC4 は UCAC4、
XZ・ZC は XZ80Q、SAO は SAO)。
表に入る星: G ≤ 16 の DR4 の星と DR3 だけにある星の全部(Sesame の座標の精密化に使う)と、星表番号から指される星。
UCAC4 で位置で Gaia と対応付けられなかった星は、UCAC4 に付いている Hipparcos・Tycho-2 の番号(u4supl.dat・u4xtycho)の
対応する Gaia の星が XID_ARCSEC 以内にあればその星を、無ければ UCAC4 の位置を使う。
  python stage4_assemble.py
出力: out\\gaia-dr4-g16.zgaia と、その SHA256(.sha256)"""
import hashlib
import struct
import time
import warnings

import numpy as np
import pyarrow as pa
import pyarrow.compute as pc
import pyarrow.parquet as pq

import zgaia as Z
from astro import chord_to_arcsec, unit
from common import G_MAX, GAIA_EPOCH, OUT, RAW, WORK, duck, posix

XID_ARCSEC = 3.0

NOTICE = """zahyou のクロスマッチ表(Gaia DR4。G <= 16 の星の全部と、HIP・TYC・UCAC4・SAO・XZ・ZC の全番号)
位置の元期は J2017.5(ICRS)。HIP・TYC・UCAC4・SAO・XZ・ZC の星表番号から星の位置を検索するための表です。
位置は Gaia DR4、DR4 に無い星は Gaia DR3、Gaia と対応付けられなかった星は元の星表のものです(星ごとに位置の出典を記録)。

This file contains data derived from the Gaia DR4 and Gaia DR3 catalogues:
  This work has made use of data from the European Space Agency (ESA) mission Gaia
  (https://www.cosmos.esa.int/gaia), processed by the Gaia Data Processing and Analysis Consortium
  (DPAC, https://www.cosmos.esa.int/web/gaia/dpac/consortium). Funding for the DPAC has been provided
  by national institutions, in particular the institutions participating in the Gaia Multilateral Agreement.
  Credit: ESA/Gaia/DPAC. Licence: CC BY-NC 3.0 IGO (https://creativecommons.org/licenses/by-nc/3.0/igo/).
  Gaia DR4 does not include cross-matches with external catalogues. HIP and TYC are linked through the
  Gaia DR3 best-neighbour tables (Hipparcos-2, Tycho-2/TDSC merge) and gaiadr4.dr3_neighbourhood (probable_match,
  or within 60 mas, or the nearest DR4 source within 500 mas with |magnitude_difference| < 0.5 that is not the
  probable match of another DR3 source), and the
  rest of TYC (including Tycho-2 supplements and Tycho-1) and of HIP (stars with a Hipparcos-2 solution) by position
  and magnitude at the catalogue epochs.
  Stars in Gaia DR3 without a Gaia DR4 counterpart in gaiadr4.dr3_neighbourhood keep the Gaia DR3 position
  propagated to J2017.5 with Gaia DR3 proper motions.
UCAC4 (Zacharias et al. 2013, AJ 145, 44): matched to Gaia DR4 (then to the Gaia DR3 stars without a DR4
  counterpart, then to fainter Gaia DR4 stars) by position and magnitude by the zahyou project, mainly by comparing
  UCAC4 positions at their central epochs with Gaia positions moved back by Gaia proper motions; the rest through
  the UCAC4 Hipparcos/Tycho-2 cross-identifications, or else the UCAC4 position propagated to J2017.5.
Hipparcos (van Leeuwen 2007, A&A 474, 653; ESA 1997, SP-1200), Tycho-2 (Hog et al. 2000, A&A 355, L27) and
  Tycho-1 (ESA 1997): stars without a Gaia counterpart keep the catalogue position propagated to J2017.5.
  Credit: ESA. Licence: CC BY-NC 3.0 IGO.
  TYC identifiers that are in SIMBAD but in none of the Tycho catalogues follow the Gaia DR3 source given by SIMBAD,
  or else the SIMBAD position (SIMBAD: Wenger et al. 2000, A&AS 143, 9; this research has made use of the SIMBAD
  database, operated at CDS, Strasbourg, France).
XZ80Q (D. Herald 2003, VizieR I/291; based on XZ80P by M. Soma and XZ80N by D. W. Dunham & W. H. Warren Jr.; the XZ
  catalogue was created at the U.S. Naval Observatory) and the ZC numbers in it (Robertson 1940, Astron. Pap. Amer.
  Ephemeris 10, 2): matched to Gaia by position at J2000.0, through the
  Hipparcos/Tycho-2 numbers given in I/291, or through the SAO number; the rest keep the XZ80Q position.
  XZ numbers deleted as duplicates in I/291 follow the star they duplicate; stars deleted for their ecliptic latitude
  are matched in the same way using the XZ80P positions and SAO numbers (M. Soma 1999, XZ80P, as archived from
  sorry.vse.cz); ZC numbers given only in XZ80N (Dunham & Warren 1995, VizieR I/201) follow that XZ star.
  The other ZC numbers (stars beyond the XZ latitude limit) are matched to Gaia through the ZC field of XZ80P, the SAO
  numbers or the B1950.0 positions of Robertson's catalogue as transcribed by P. Schlyter (zc.zip,
  https://stjarnhimlen.se/zc/), always checked against those B1950.0 positions.
  XZ numbers without position data anywhere (never used, false or non-existent entries, and stars of the
  "J" catalogue removed in XZ94E) are marked as such.
SAO (SAO Staff 1966; VizieR I/131A): SAO numbers in XZ80Q follow the XZ80Q star; the others are matched through
  HD numbers to Hipparcos, or to Gaia by position at J2000.0 and magnitude; the rest keep the SAO position.
  Deleted SAO entries are matched by their B1950.0 (FK4) positions converted to J2000.0 (FK5).
Catalogues retrieved from VizieR: CDS/VizieR (doi:10.26093/cds/vizier; Ochsenbein et al. 2000, A&AS 143, 23).
  SIMBAD and VizieR are operated at CDS, Strasbourg, France.
This table was made by the zahyou project by cross-matching and combining the data above; it is not the original
  catalogues. Licence: CC BY-NC 3.0 IGO (https://creativecommons.org/licenses/by-nc/3.0/igo/). Commercial use of the
  Gaia, Hipparcos and Tycho data requires prior permission from ESA (data.licences@esa.int).
この表は CC BY-NC 3.0 IGO の下で配ります(非営利。出典の表示が必要)。zahyou のプログラム本体の MIT ライセンスとは別です。
"""


warnings.filterwarnings("ignore", message="Arrow output on a DB-API result")

COLS = ["source_id", "ra", "dec", "pmra", "pmdec", "g"]


class Stars:
    """表に入れる星を順に足していく(並べ替える前の番号で数える)。"""

    def __init__(self):
        self.parts = {k: [] for k in ("ra", "dec", "pmra", "pmdec", "mag", "src")}
        self.n = 0

    def add(self, ra, dec, pmra, pmdec, mag, src):
        ra = np.asarray(ra, np.float64)
        first = self.n
        for k, v in (("ra", ra), ("dec", dec), ("pmra", pmra), ("pmdec", pmdec), ("mag", mag)):
            self.parts[k].append(np.asarray(v, np.float64))
        self.parts["src"].append(np.broadcast_to(np.asarray(src, np.int8), ra.shape).copy())
        self.n += len(ra)
        return first + np.arange(len(ra))

    def arrays(self):
        return {k: np.concatenate(v) for k, v in self.parts.items()}


def col(t, k, dtype=np.float64):
    return t.column(k).to_numpy(zero_copy_only=False).astype(dtype)


def main():
    t0 = time.time()
    con = duck()
    hip = pq.read_table(WORK / "hip_map.parquet")
    tyc = pq.read_table(WORK / "tyc_map.parquet")
    um = pq.read_table(WORK / "ucac4_map", columns=["key", "source_id", "src"])
    xs = pq.read_table(WORK / "xzsao_map.parquet")
    xs_gaia = xs.filter(pc.equal(xs.column("target"), "gaia"))

    def ids(t, src):
        return t.filter(pc.equal(t.column("src"), src)).column("source_id").to_numpy()

    ref4 = np.unique(np.concatenate([ids(hip, "dr4"), ids(tyc, "dr4"), ids(um, "dr4"), ids(xs_gaia, "dr4")]))
    ref3 = np.unique(np.concatenate([ids(hip, "dr3"), ids(tyc, "dr3"), ids(um, "dr3"), ids(xs_gaia, "dr3")]))
    print(f"星表番号から指される Gaia の星: DR4 {len(ref4):,}、DR3 {len(ref3):,}", flush=True)

    # ---- Gaia DR4: G <= 16 の全部と、指される星(G < 17 はステップ 1、それより暗い星はステップ 1c、どちらにも無ければ gaia_source)
    g = pq.read_table(WORK / "g17", columns=COLS)
    g = g.filter((col(g, "g") <= G_MAX) | np.isin(g.column("source_id").to_numpy(), ref4))
    gf = pq.read_table(WORK / "g_faint", columns=COLS)
    gf = gf.filter(np.isin(gf.column("source_id").to_numpy(), ref4))
    tabs = [g, gf.cast(g.schema)]
    missing = np.setdiff1d(ref4, np.concatenate([t.column("source_id").to_numpy() for t in tabs]))
    print(f"DR4 の星: G<17 から {g.num_rows:,}、G≥17 から {gf.num_rows:,}、どちらにも無い指される星 {len(missing):,}"
          f"({time.time() - t0:.0f} 秒)", flush=True)
    if len(missing):
        files = [posix(RAW / "gaia_source" / r) for r in (RAW / "gaia_source" / "_verified.txt").read_text().split()]
        con.register("missing", pa.table({"source_id": missing}))
        extra = con.execute(f"""
            SELECT source_id, ra, dec, pmra, pmdec, CAST(phot_g_mean_mag AS FLOAT) AS g
            FROM read_parquet({files!r}, hive_partitioning = false) SEMI JOIN missing USING (source_id)
        """).to_arrow_table()
        print(f"  gaia_source から足した {extra.num_rows:,}({time.time() - t0:.0f} 秒)", flush=True)
        tabs.append(extra.cast(g.schema))
    d4 = pa.concat_tables(tabs)
    assert np.isin(ref4, d4.column("source_id").to_numpy()).all()
    S = Stars()
    pre4 = S.add(col(d4, "ra"), col(d4, "dec"), col(d4, "pmra"), col(d4, "pmdec"), col(d4, "g"), Z.SRC["dr4"])
    sid4 = d4.column("source_id").to_numpy()

    # ---- DR3 だけにある星: G <= 16 の全部と、指される星(位置は DR3 の位置を J2017.5 に換算したもの)
    d3 = pq.read_table(WORK / "g17_dr3", columns=COLS)
    d3 = d3.filter((col(d3, "g") <= G_MAX) | np.isin(d3.column("source_id").to_numpy(), ref3))
    assert np.isin(ref3, d3.column("source_id").to_numpy()).all()
    pre3 = S.add(col(d3, "ra"), col(d3, "dec"), col(d3, "pmra"), col(d3, "pmdec"), col(d3, "g"), Z.SRC["dr3"])
    sid3 = d3.column("source_id").to_numpy()
    n_gaia = S.n
    print(f"Gaia の星 {n_gaia:,}(DR4 {len(sid4):,}、DR3 だけにある星 {len(sid3):,})", flush=True)

    lookups = {}
    for src, sids, pre in (("dr4", sid4, pre4), ("dr3", sid3, pre3)):
        o = np.argsort(sids)
        lookups[src] = (sids[o], pre[o])

    def star_of(t):
        """map の行 → 並べ替える前の星の番号(無ければ -1)。"""
        source_ids = t.column("source_id").to_numpy()
        srcs = t.column("src").to_numpy(zero_copy_only=False)
        out = np.full(len(source_ids), -1, np.int64)
        for src, (ss, si) in lookups.items():
            m = srcs == src
            if not m.any():
                continue
            j = np.minimum(np.searchsorted(ss, source_ids[m]), len(ss) - 1)
            ok = ss[j] == source_ids[m]
            o = np.full(int(m.sum()), -1, np.int64)
            o[ok] = si[j[ok]]
            out[m] = o
        return out

    # ---- HIP・TYC で Gaia に対応付けられなかった星(元の星表の位置)。同じ位置・同じ出典の星は 1 つにまとめる
    fb = pq.read_table(WORK / "hiptyc_fallback.parquet")
    fb_kind = fb.column("kind").to_numpy(zero_copy_only=False)
    fb_key = fb.column("key").to_numpy().astype(np.int64)
    fb_src = np.array([Z.SRC[s] for s in fb.column("src").to_pylist()], np.int8)
    key3 = np.column_stack([np.round(col(fb, "ra"), 9), np.round(col(fb, "dec"), 9), fb_src])
    _, first, inv = np.unique(key3, axis=0, return_index=True, return_inverse=True)
    inv = inv.ravel()
    pre_fb = S.add(col(fb, "ra")[first], col(fb, "dec")[first], col(fb, "pmra")[first], col(fb, "pmdec")[first],
                   col(fb, "mag")[first], fb_src[first])
    fb_star = pre_fb[inv]

    # ---- HIP・TYC → 並べ替える前の星の番号
    hip_pre = {}
    for n, s in zip(hip.column("hip").to_numpy().tolist(), star_of(hip).tolist()):
        assert s >= 0
        hip_pre[n] = s
    for n, s in zip(fb_key[fb_kind == "hip"].tolist(), fb_star[fb_kind == "hip"].tolist()):
        hip_pre.setdefault(n, s)
    t_key = np.concatenate([Z.tyc_key(tyc.column("tyc1").to_numpy(), tyc.column("tyc2").to_numpy(),
                                      tyc.column("tyc3").to_numpy()).astype(np.int64), fb_key[fb_kind == "tyc"]])
    t_pre = np.concatenate([star_of(tyc), fb_star[fb_kind == "tyc"]])
    assert (t_pre >= 0).all()
    o = np.argsort(t_key, kind="stable")
    t_key, t_pre = t_key[o], t_pre[o]
    u = np.concatenate([[True], t_key[1:] != t_key[:-1]])
    t_key, t_pre = t_key[u], t_pre[u]

    # ---- UCAC4
    zs = []
    for line in (RAW / "ucac4" / "u4i" / "zone_stats").read_text().splitlines():
        f = line.split()
        if len(f) == 6 and f[0].isdigit():
            zs.append(int(f[1]))
    assert len(zs) == 900
    zone_start = np.concatenate([[0], np.cumsum(zs)]).astype(np.int64)
    ucac_total = int(zone_start[-1])

    def upos(k):
        return zone_start[k // 1_000_000 - 1] + (k % 1_000_000) - 1

    ucac_pre = np.full(ucac_total, -1, np.int64)
    uk = um.column("key").to_numpy().astype(np.int64)
    us = star_of(um)
    assert (us >= 0).all()
    ucac_pre[upos(uk)] = us
    nm = pq.read_table(WORK / "ucac4_nomatch", columns=["key", "ra", "dec", "pmra", "pmdec", "magm", "pm_ok", "rnm"])
    nk = nm.column("key").to_numpy().astype(np.int64)
    # UCAC4 に付いている Hipparcos・Tycho-2 の番号 → その星の Gaia の星
    sup = np.loadtxt(RAW / "ucac4" / "u4i" / "u4supl.dat", usecols=(0, 2), dtype=np.int64)
    sup = sup[sup[:, 1] > 0]
    rnm2hip = dict(zip(sup[:, 0].tolist(), sup[:, 1].tolist()))
    xt = np.loadtxt(RAW / "ucac4" / "u4i" / "u4xtycho", usecols=(0, 1), dtype=np.int64)
    # Tycho-2 の番号は tyc1 × 10^8 + tyc2 × 100 + tyc3 の 1 つの数
    xt_key = Z.tyc_key(xt[:, 0] // 100_000_000, (xt[:, 0] // 100) % 1_000_000, xt[:, 0] % 100).astype(np.int64)
    key2tyc = dict(zip(xt[:, 1].tolist(), xt_key.tolist()))
    tyc_pre = dict(zip(t_key.tolist(), t_pre.tolist()))
    rnm = nm.column("rnm").to_numpy().tolist()
    nkl = nk.tolist()
    cand = np.full(len(nk), -1, np.int64)
    how = np.zeros(len(nk), np.int8)
    for i in range(len(nk)):
        h = rnm2hip.get(rnm[i])
        s = hip_pre.get(h, -1) if h is not None else -1
        if 0 <= s < n_gaia:
            cand[i], how[i] = s, 1
            continue
        tk = key2tyc.get(nkl[i])
        s = tyc_pre.get(tk, -1) if tk is not None else -1
        if 0 <= s < n_gaia:
            cand[i], how[i] = s, 2
    A = S.arrays()
    has = cand >= 0
    sep = np.full(len(nk), np.inf)
    sep[has] = chord_to_arcsec(np.linalg.norm(unit(col(nm, "ra")[has], col(nm, "dec")[has])
                                              - unit(A["ra"][cand[has]], A["dec"][cand[has]]), axis=1))
    ok = has & (sep < XID_ARCSEC)
    ucac_pre[upos(nk[ok])] = cand[ok]
    print("UCAC4 で位置で対応付けられなかった星 {:,}: Hipparcos の番号から Gaia の星 {:,}、Tycho-2 の番号から {:,}"
          "(候補のうち {}″ を超えて離れているので使わない {:,})".format(
              len(nk), int((ok & (how == 1)).sum()), int((ok & (how == 2)).sum()), XID_ARCSEC, int((has & ~ok).sum())), flush=True)
    rest = ~ok
    pm_ok = nm.column("pm_ok").to_numpy(zero_copy_only=False)[rest]
    pre_u = S.add(col(nm, "ra")[rest], col(nm, "dec")[rest], np.where(pm_ok, col(nm, "pmra")[rest], np.nan),
                  np.where(pm_ok, col(nm, "pmdec")[rest], np.nan), col(nm, "magm")[rest], Z.SRC["ucac4"])
    ucac_pre[upos(nk[rest])] = pre_u
    assert (ucac_pre >= 0).all(), "星を指さない UCAC4 の番号がある"
    # 確かめる用: UCAC4 の番号 → Gaia の星(source_id と、DR4 か DR3 か)
    sid_pre = np.concatenate([sid4, sid3])
    c = cand[ok]
    pq.write_table(pa.table({"key": nk[ok], "source_id": sid_pre[c], "src": np.where(c < len(sid4), "dr4", "dr3"),
                             "via": np.where(how[ok] == 1, "hip", "tyc"), "sep_mas": (sep[ok] * 1000).astype(np.float32)}),
                   WORK / "ucac4_xid.parquet")

    # ---- XZ・ZC・SAO(ステップ 2b)。元の星表の位置の星は、同じ位置・同じ出典なら 1 つにまとめる
    xk = xs.column("kind").to_numpy(zero_copy_only=False)
    xkey = xs.column("key").to_numpy()
    xt = xs.column("target").to_numpy(zero_copy_only=False)
    xref = xs.column("ref").to_numpy()
    xpre = np.full(len(xkey), -1, np.int64)
    g = xt == "gaia"
    xpre[g] = star_of(xs_gaia)
    o = np.nonzero(xt == "own")[0]
    if len(o):
        osrc = np.array([Z.SRC[v] for v in xs.column("src").to_numpy(zero_copy_only=False)[o]], np.int8)
        ora, ode = col(xs, "ra")[o], col(xs, "dec")[o]
        key3 = np.column_stack([np.round(ora, 9), np.round(ode, 9), osrc])
        _, first, inv = np.unique(key3, axis=0, return_index=True, return_inverse=True)
        pre_o = S.add(ora[first], ode[first], col(xs, "pmra")[o][first], col(xs, "pmdec")[o][first],
                      col(xs, "mag")[o][first], osrc[first])
        xpre[o] = pre_o[inv.ravel()]
    for t, d in (("hip", hip_pre), ("tyc", tyc_pre)):
        m = xt == t
        xpre[m] = [d.get(int(r), -1) for r in xref[m]]
    xz_pre = {int(k): int(p) for k, p, kk in zip(xkey, xpre, xk) if kk == "xz"}
    m = xt == "xz"
    xpre[m] = [xz_pre.get(int(r), -1) for r in xref[m]]
    empty = xt == "none"   # 番号はあるが位置のデータが無い
    assert (xpre[~empty] >= 0).all(), "星を指さない XZ・ZC・SAO の番号がある"
    cat_pre = {}
    for kind in ("sao", "xz", "zc"):
        m = xk == kind
        cat_pre[kind] = (xkey[m].astype(np.int64), xpre[m])
    print("XZ・ZC・SAO: " + "、".join(f"{k.upper()} {len(v[0]):,}" for k, v in cat_pre.items())
          + f"(元の星表の位置の星 {len(o):,}、位置のデータが無い番号 "
          + "・".join(f"{k.upper()} {int((empty & (xk == k)).sum()):,}" for k in ("sao", "xz", "zc")) + ")", flush=True)

    A = S.arrays()
    n = S.n
    src = A["src"]
    print("星の合計 {:,}: ".format(n) + "、".join(f"{Z.SRC_LABEL[k]} {int((src == v).sum()):,}" for k, v in Z.SRC.items()),
          flush=True)

    # ---- 赤緯帯とセルに分け、セル → 赤経の順に並べる
    ncell = Z.band_ncell()
    first_cell = np.concatenate([[0], np.cumsum(ncell)]).astype(np.int64)
    n_cells = int(first_cell[-1])

    def mas(x):
        return np.round(x * 3.6e6).astype(np.int64)

    # セルは、表に書く(mas に丸めた)位置から決める。丸める前の位置で決めると、境目の星が隣のセルに入る
    ra_m = mas(A["ra"]) % 1_296_000_000
    de_m = mas(A["dec"])
    cell = Z.cell_of(ra_m / 3.6e6, de_m / 3.6e6, first_cell)
    order = np.lexsort((ra_m, cell))
    inv_order = np.empty(n, np.int64)
    inv_order[order] = np.arange(n)
    cell_start = np.searchsorted(cell[order], np.arange(n_cells + 1)).astype(np.uint32)

    def pm16(x):
        x = x[order]
        out = np.where(np.isnan(x), Z.PM_NONE, np.clip(np.round(np.nan_to_num(x)), -32767, 32767))
        return out.astype(np.int16)

    gg = A["mag"][order]
    gmag = np.where(np.isnan(gg), Z.G_NONE, np.clip(np.round((gg + Z.MAG_OFFSET) * 1000), 0, Z.G_NONE - 1)).astype(np.uint16)
    so = src[order]
    gmag |= np.where(so != Z.SRC["dr4"], Z.NOT_DR4, 0).astype(np.uint16)
    alt_idx = np.nonzero(so != Z.SRC["dr4"])[0].astype(np.uint32)
    alt_src = so[alt_idx].astype(np.uint8)

    hip_len = max(hip_pre) + 1
    hip_idx = np.full(hip_len, Z.NONE, np.uint32)
    hn = np.fromiter(hip_pre.keys(), np.int64)
    hip_idx[hn] = inv_order[np.fromiter(hip_pre.values(), np.int64)]
    tyc_idx = inv_order[t_pre].astype(np.uint32)
    ucac_idx = inv_order[ucac_pre].astype(np.uint32)
    num_idx = {}
    for kind, (keys, pres) in cat_pre.items():
        a = np.full(int(keys.max()) + 1, Z.NONE, np.uint32)
        has = pres >= 0
        a[keys[has]] = inv_order[pres[has]]
        a[keys[~has]] = Z.EMPTY
        num_idx[kind] = a
    print("星表番号: HIP {:,}、TYC {:,}、UCAC4 {:,}、".format(len(hn), len(t_key), ucac_total)
          + "、".join(f"{k.upper()} {len(v[0]):,}" for k, v in cat_pre.items()))

    # ---- 書く
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / "gaia-dr4-g16.zgaia"
    parts = {
        "band_first_cell": first_cell.astype(np.uint32), "cell_start": cell_start,
        "ra": ra_m[order].astype(np.int32), "dec": de_m[order].astype(np.int32),
        "pmra": pm16(A["pmra"]), "pmdec": pm16(A["pmdec"]), "gmag": gmag, "alt_idx": alt_idx, "alt_src": alt_src,
        "hip_idx": hip_idx, "tyc_key": t_key.astype(np.uint32), "tyc_idx": tyc_idx,
        "ucac_zone_start": zone_start.astype(np.uint32), "ucac_idx": ucac_idx,
        "sao_idx": num_idx["sao"], "xz_idx": num_idx["xz"], "zc_idx": num_idx["zc"],
        "notice": NOTICE.encode("utf-8"),
    }
    offs = {}
    pos = Z.HEADER
    for k in Z.SECTIONS:
        offs[k] = pos
        size = len(parts[k]) if k == "notice" else parts[k].nbytes
        pos += size
        pos = (pos + 7) // 8 * 8
    build = f"{time.strftime('%Y-%m-%d')} zahyou gaia-local build v{Z.VERSION}".encode()
    head = struct.pack(Z.HEAD_FMT, Z.MAGIC, Z.VERSION, Z.N_BANDS, n, n_cells, hip_len, len(t_key), ucac_total,
                       GAIA_EPOCH, G_MAX, len(parts["notice"]), len(alt_idx), len(num_idx["sao"]), len(num_idx["xz"]),
                       len(num_idx["zc"]), *[offs[k] for k in Z.SECTIONS], build)
    h = hashlib.sha256()
    tmp = path.with_suffix(".tmp")
    with open(tmp, "wb") as f:
        def w(b):
            f.write(b)
            h.update(b)
        w(head + b"\0" * (Z.HEADER - len(head)))
        cur = Z.HEADER
        for k in Z.SECTIONS:
            assert cur == offs[k]
            b = parts[k] if k == "notice" else parts[k].tobytes()
            w(b)
            cur += len(b)
            pad = (cur + 7) // 8 * 8 - cur
            w(b"\0" * pad)
            cur += pad
    tmp.replace(path)
    (OUT / "gaia-dr4-g16.zgaia.sha256").write_text(f"{h.hexdigest()}  gaia-dr4-g16.zgaia\n")
    print(f"書いた: {path} {path.stat().st_size:,} バイト sha256 {h.hexdigest()}({time.time() - t0:.0f} 秒)")


if __name__ == "__main__":
    main()
