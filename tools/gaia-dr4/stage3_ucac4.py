"""ステップ 3: UCAC4 の星を Gaia の星と位置でクロスマッチする(UCAC4 と Gaia の公式のクロスマッチ表は DR1 の分しか無いため)。
ゾーン(0.2°)ごとに、ステップ 1 の G < 17 の DR4 の星(隣のゾーンの星も含む)を相手に、次の順で探す(出力の pass 列):
  1 = DR4 の星を Gaia の固有運動で UCAC4 の平均元期(central epoch。cepra・cepdc。古い乾板を含むので 1970 年前後のことも多い)
      に換算し、UCAC4 の平均元期の位置と R1_ARCSEC 以内の星。UCAC4 で実際に測った位置と比べるので、UCAC4 の固有運動の誤差が乗らない
  2 = UCAC4 の J2000 の位置を UCAC4 の固有運動で J2017.5 に換算し、R_ARCSEC 以内の星(Gaia に固有運動の無い星や、
      平均元期の値が怪しい星のため)
  3 = 1 と同じ比べ方で、半径を R_ARCSEC に広げる
  4 = 2017.5 で SAT_ARCSEC 以内にあり、Gaia が DMAG_MAX 等以上明るい星
  5〜8 = 1〜4 で見つからなかった星を、ステップ 1b の DR3 だけにある星(DR4 に無い星)を相手に 1〜4 と同じ順で探す
  9〜12 = それでも見つからなかった星を、ステップ 1c の G ≥ 17 の DR4 の星を相手に 1〜4 と同じ順で探す
  13 = それでも見つからなかった星を、平均元期で R13_ARCSEC 以内、|G - magm - 中央値| < DMAG13 の星が 1 つだけならその星
       (G < 17 の DR4 の星を先に、DR4 に候補が無ければ DR3 だけにある星。位置が 1.5〜2″ ずれた UCAC4 の星のため)
  14 = それでも見つからなかった星を、平均元期で SAT_ARCSEC 以内のいちばん近い Gaia の星(G < 17 の DR4・DR3 だけにある星・
       G ≥ 17 の DR4)。等級の条件は付けず、2 番目に近い星が R13_ARCSEC 以内で、いちばん近い星の 2 倍(0.6″)より近ければ
       選ばない。13 の候補(等級の合う星)がある星も選ばない。位置は UCAC4 が測った位置と 0.3″ 以内で変わらない
       (UCAC4 の等級が 2〜3 等明るく出ている星。重なった星か UCAC4 の等級の誤り)
どの pass も、等級の差 |G - magm - 中央値| が DMAG_MAX 未満の星を候補にし(1・3 は SAT_ARCSEC 以内で Gaia がずっと明るい星も
候補にする。明るい星は UCAC4 の等級が飽和して暗く出る)、候補が複数あれば (角距離 / SCORE_R)² + (等級の差 / SCORE_M)² の
小さい星を選ぶ(いちばん近い星を選ぶと、DR4 で分かれた二重星のすぐそばの暗い方を選びやすい)。
この順は、Occult(Gaia DR3 版)の UCAC4 の対応との一致で決めた(6 ゾーン 56.6 万個の星で、2017.5 を先にしたときの 99.28% → 99.39%、
別の星を選んだ数 2,610 → 2,328)。13・14 は、1〜12 で見つからなかった 356 万個の星で Occult・SIMBAD の同定と比べて決めた
(同定のある星で、13 は 25,862 対 1,866 = 93%、14 は 16,495 対 315 = 98% が同じ星を選ぶ)。
  python stage3_ucac4.py [ゾーン番号 ...] [--sample]   ゾーンの省略で全 900 ゾーン。--sample はステップ 1 のサンプル実行(g17_sample)を
                                                        相手にして、出力を *_sample に書き、等級の差も指定のゾーンで測る
出力: work\\ucac4_map\\z###.parquet(key, source_id, src, sep_mas, g, magm, pm_ok, n_cand, pass)・ucac4_nomatch\\z###.parquet
(key, ra, dec(J2017.5), pmra, pmdec, magm, objt, cdf, pm_ok, rnm)。src は "dr4" か "dr3"(source_id がどちらの番号か)"""
import concurrent.futures as cf
import sys
import time

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
from scipy.spatial import cKDTree

from astro import chord, chord_to_arcsec, propagate, unit
from common import GAIA_EPOCH, N_ZONE, RAW, WORK

R1_ARCSEC = 1.0         # pass 1: UCAC4 の平均元期で比べるときの半径
R_ARCSEC = 1.5          # pass 2・3 の半径
DMAG_MAX = 2.0          # |G - magm - 中央値| の上限(magm が有るとき)
SAT_ARCSEC = 0.3        # この内側なら、Gaia が DMAG_MAX 等以上明るくても同じ星とみる
EP_BIN = 4.0            # 平均元期を何年ごとにまとめて Gaia の星の位置を換算するか
SCORE_R = 0.3           # 候補を選ぶスコアの、角距離のスケール [″](1 対 1 の組の角距離の広がり)
SCORE_M = 0.4           # 同じく等級の差のスケール [等](1 対 1 の組の G - magm の広がり)
R13_ARCSEC = 2.0        # pass 13 の半径(pass 14 の 2 番目の星もこの内側を見る)
DMAG13 = 0.75           # pass 13: |G - magm - 中央値| の上限
G_MINUS_MAGM = None     # 中央値。main() が最初に、ばらまいたゾーンの 1 対 1 で近い組から測って入れる
CALIB_ZONES = list(range(15, 900, 45))   # 測るのに使うゾーン(南から北まで 20 本)


def score(sep, dm):
    """候補のスコア(小さいほど良い)。等級が無ければ角距離だけ。"""
    return (sep / SCORE_R) ** 2 + np.where(np.isnan(dm), 0.0, dm / SCORE_M) ** 2

U4 = np.dtype([("ra", "<i4"), ("spd", "<i4"), ("magm", "<i2"), ("maga", "<i2"), ("sigmag", "i1"), ("objt", "i1"),
               ("cdf", "i1"), ("sigra", "i1"), ("sigdc", "i1"), ("na1", "i1"), ("nu1", "i1"), ("cu1", "i1"),
               ("cepra", "<i2"), ("cepdc", "<i2"), ("pmrac", "<i2"), ("pmdc", "<i2"), ("sigpmr", "i1"), ("sigpmd", "i1"),
               ("pts_key", "<i4"), ("j", "<i2"), ("h", "<i2"), ("k", "<i2"), ("q", "i1", (3,)), ("e2", "i1", (3,)),
               ("apasm", "<i2", (5,)), ("apase", "i1", (5,)), ("gcflg", "i1"), ("icf", "<i4"), ("leda", "i1"),
               ("x2m", "i1"), ("rnm", "<i4"), ("zn2", "<i2"), ("rn2", "<i4")])
assert U4.itemsize == 78


def load_hpm():
    """u4hpm.dat: 固有運動が 2 バイトに収まらない 32 星。rnm → (pmra, pmdec) [mas/年]"""
    out = {}
    for line in (RAW / "ucac4" / "u4i" / "u4hpm.dat").read_text().splitlines():
        f = line.split()
        if len(f) >= 5 and f[0].isdigit():
            out[int(f[0])] = (int(f[3]) / 10.0, int(f[4]) / 10.0)
    return out


HPM = None


G17 = "g17"


def gaia_zone(z, sub=None):
    files = sorted((WORK / (sub or G17) / f"zone={z}").glob("*.parquet"))
    if not files:
        return None
    return pq.read_table([str(f) for f in files], columns=["source_id", "ra", "dec", "g", "pmra", "pmdec"])


def gaia_near(z, sub=None):
    """ゾーン z と上下のゾーンの Gaia の星(source_id, ra, dec, G, pmra, pmdec)。固有運動の無い星は 0。
    sub を省くとステップ 1 の DR4 の星、"g17_dr3" ならステップ 1b の DR3 だけにある星、"g_faint" ならステップ 1c の暗い DR4 の星。"""
    tabs = [t for t in (gaia_zone(zz, sub) for zz in (z - 1, z, z + 1) if 1 <= zz <= N_ZONE) if t is not None]
    if not tabs:
        e = np.empty(0)
        return np.empty(0, np.int64), e, e, e, e, e
    cols = [np.concatenate([t.column(k).to_numpy(zero_copy_only=False) for t in tabs])
            for k in ("source_id", "ra", "dec", "g", "pmra", "pmdec")]
    return (cols[0], cols[1], cols[2], cols[3].astype(np.float64),
            np.nan_to_num(cols[4].astype(np.float64)), np.nan_to_num(cols[5].astype(np.float64)))


def calibrate_zone(z):
    """等級の差を測る: 1.5″ 以内に相手が 1 つだけで、0.3″ 以内の組の G - magm。"""
    a = np.fromfile(RAW / "ucac4_u4b" / f"z{z:03d}", dtype=U4)
    ra, de, _, _, _, magm = ucac_positions(a)
    _, g_ra, g_de, g_g, _, _ = gaia_near(z)
    dist, idx = cKDTree(unit(g_ra, g_de)).query(unit(ra, de), k=2, distance_upper_bound=chord(R_ARCSEC))
    one = (idx[:, 0] < len(g_g)) & (idx[:, 1] >= len(g_g))
    sep = chord_to_arcsec(np.where(one, dist[:, 0], 0))
    ok = one & (sep < 0.3) & ~np.isnan(magm)
    return g_g[idx[ok, 0]] - magm[ok]


def ucac_pm(a):
    """UCAC4 の行の J2000 の位置 [度] と固有運動 [mas/年](2 バイトに収まらない星は u4hpm.dat から)。"""
    ra0 = a["ra"] / 3.6e6
    de0 = (a["spd"].astype(np.int64) - 324_000_000) / 3.6e6
    pmra = a["pmrac"] / 10.0
    pmde = a["pmdc"] / 10.0
    big = (a["pmrac"] == 32767) | (a["pmdc"] == 32767)
    for i in np.nonzero(big)[0]:
        pmra[i], pmde[i] = HPM[int(a["rnm"][i])]
    return ra0, de0, pmra, pmde


def ucac_positions(a):
    """UCAC4 の行から、J2017.5 の位置・固有運動・固有運動が有効か・magm。"""
    ra0, de0, pmra, pmde = ucac_pm(a)
    # 固有運動の誤差の欄が「データなし」なら固有運動 0 として扱う(注 8)
    pm_ok = ~((a["pmrac"] == 0) & (a["pmdc"] == 0) & ((a["sigpmr"].astype(int) + 128) >= 255))
    ra, de = propagate(ra0, de0, pmra, pmde, GAIA_EPOCH - 2000.0)
    magm = np.where(a["magm"] >= 20000, np.nan, a["magm"] / 1000.0)
    return ra, de, pmra, pmde, pm_ok, magm


def cep_pass(a, magm, g_ra, g_de, g_g, g_pmra, g_pmde, off, radius):
    """pass 1・3: UCAC4 の平均元期の位置と、Gaia の固有運動でその元期に換算した Gaia の星を比べる。
    返り値: 星ごとの Gaia の星の番号(無ければ -1)と、平均元期での角距離 [″]。"""
    ra0, de0, pmra, pmde = ucac_pm(a)
    ep = 1900 + (a["cepra"].astype(np.float64) + a["cepdc"].astype(np.float64)) / 200.0
    ra_c, de_c = propagate(ra0, de0, pmra, pmde, ep - 2000.0)
    best = np.full(len(a), -1, np.int64)
    bsep = np.full(len(a), np.nan)
    if not len(g_ra):
        return best, bsep
    binc = np.floor(ep / EP_BIN) * EP_BIN + EP_BIN / 2
    for bc in np.unique(binc):
        m = np.nonzero(binc == bc)[0]
        gra_b, gde_b = propagate(g_ra, g_de, g_pmra, g_pmde, bc - GAIA_EPOCH)
        # 元期の幅の中で動く分(EP_BIN / 2 年 × 500 mas/年まで)を足して探し、各星の元期で測り直す
        d, idx = cKDTree(unit(gra_b, gde_b)).query(unit(ra_c[m], de_c[m]), k=8,
                                                   distance_upper_bound=chord(radius + EP_BIN / 2 * 0.5))
        f = idx < len(g_ra)
        j = np.minimum(idx, len(g_ra) - 1)
        qa, qd = propagate(gra_b[j], gde_b[j], g_pmra[j], g_pmde[j], (ep[m] - bc)[:, None])
        sep = np.where(f, chord_to_arcsec(np.linalg.norm(unit(qa.ravel(), qd.ravel()).reshape(len(m), -1, 3)
                                                         - unit(ra_c[m], de_c[m])[:, None, :], axis=2)), np.inf)
        dm = g_g[j] - magm[m][:, None] - off
        ok = (sep < radius) & (np.isnan(magm[m])[:, None] | (np.abs(dm) < DMAG_MAX))
        ok |= (sep < SAT_ARCSEC) & (dm <= -DMAG_MAX)
        so = np.where(ok, score(sep, dm), np.inf)
        k = so.argmin(axis=1)
        r = np.arange(len(m))
        h = np.isfinite(so[r, k])
        best[m[h]] = j[r, k][h]
        bsep[m[h]] = sep[r, k][h]
    return best, bsep


def cep_all(a, g_ra, g_de, g_pmra, g_pmde, radius):
    """平均元期で radius 以内の Gaia の星を全部。返り値: (UCAC4 の行, Gaia の星の番号, 角距離 [″])。"""
    ra0, de0, pmra, pmde = ucac_pm(a)
    ep = 1900 + (a["cepra"].astype(np.float64) + a["cepdc"].astype(np.float64)) / 200.0
    ra_c, de_c = propagate(ra0, de0, pmra, pmde, ep - 2000.0)
    out = ([], [], [])
    if not len(g_ra) or not len(a):
        return tuple(np.empty(0, t) for t in (np.int64, np.int64, np.float64))
    binc = np.floor(ep / EP_BIN) * EP_BIN + EP_BIN / 2
    for bc in np.unique(binc):
        m = np.nonzero(binc == bc)[0]
        gra_b, gde_b = propagate(g_ra, g_de, g_pmra, g_pmde, bc - GAIA_EPOCH)
        d, idx = cKDTree(unit(gra_b, gde_b)).query(unit(ra_c[m], de_c[m]), k=8,
                                                   distance_upper_bound=chord(radius + EP_BIN / 2 * 0.5))
        f = idx < len(g_ra)
        j = np.minimum(idx, len(g_ra) - 1)
        qa, qd = propagate(gra_b[j], gde_b[j], g_pmra[j], g_pmde[j], (ep[m] - bc)[:, None])
        sep = np.where(f, chord_to_arcsec(np.linalg.norm(unit(qa.ravel(), qd.ravel()).reshape(len(m), -1, 3)
                                                         - unit(ra_c[m], de_c[m])[:, None, :], axis=2)), np.inf)
        ii, cc = np.nonzero(sep < radius)
        out[0].append(m[ii])
        out[1].append(j[ii, cc])
        out[2].append(sep[ii, cc])
    return tuple(np.concatenate(x) for x in out)


def last_passes(a, magm, z, off):
    """pass 13・14。a・magm は 1〜12 で見つからなかった星。返り値: 星ごとの (pass, source_id, G, 角距離 [″], src(0 = DR4、1 = DR3))。"""
    n = len(a)
    how = np.zeros(n, np.int8)
    sid = np.zeros(n, np.int64)
    gg = np.full(n, np.nan)
    sp = np.full(n, np.nan)
    src = np.zeros(n, np.int8)
    rows, sets, sids, seps, gs = [], [], [], [], []
    for code, sub in ((0, None), (1, "g17_dr3"), (2, "g_faint")):
        g_sid, g_ra, g_de, g_g, g_pmra, g_pmde = gaia_near(z, sub)
        r, j, d = cep_all(a, g_ra, g_de, g_pmra, g_pmde, R13_ARCSEC)
        rows.append(r)
        sets.append(np.full(len(r), code, np.int8))
        sids.append(g_sid[j] if len(j) else np.empty(0, np.int64))
        seps.append(d)
        gs.append(g_g[j] if len(j) else np.empty(0))
    r, code, cs, d, g = (np.concatenate(x) for x in (rows, sets, sids, seps, gs))
    if not len(r):
        return how, sid, gg, sp, src
    dm = g - magm[r] - off
    okb = ~np.isnan(dm) & (np.abs(dm) < DMAG13) & (code < 2)
    nb_any = np.bincount(r[okb], minlength=n)
    # pass 13: DR4 を先に、DR4 に候補が無い星だけ DR3 だけにある星
    for c in (0, 1):
        m = okb & (code == c)
        cnt = np.bincount(r[m], minlength=n)
        take = m & (cnt[r] == 1) & (how[r] == 0)
        if c == 1:
            take &= np.bincount(r[okb & (code == 0)], minlength=n)[r] == 0
        t = r[take]
        how[t], sid[t], gg[t], sp[t], src[t] = 13, cs[take], g[take], d[take], c
    # pass 14: いちばん近い星が SAT_ARCSEC 以内で、2 番目が十分遠い
    o = np.lexsort((d, r))
    r2, d2 = r[o], d[o]
    first = np.r_[True, r2[1:] != r2[:-1]]
    fi = o[first]
    second = np.full(n, np.inf)
    nxt = np.nonzero(~first & np.r_[False, first[:-1]])[0]
    second[r2[nxt]] = d2[nxt]
    take = np.zeros(len(r), bool)
    take[fi] = True
    take &= (d <= SAT_ARCSEC) & (second[r] > 2 * np.maximum(d, SAT_ARCSEC)) & (how[r] == 0) & (nb_any[r] == 0)
    t = r[take]
    how[t], sid[t], gg[t], sp[t], src[t] = 14, cs[take], g[take], d[take], np.where(code[take] == 1, 1, 0)
    return how, sid, gg, sp, src


def match_zone(z):
    a = np.fromfile(RAW / "ucac4_u4b" / f"z{z:03d}", dtype=U4)
    n = len(a)
    ra, de, pmra, pmde, pm_ok, magm = ucac_positions(a)
    key = (z * 1_000_000 + np.arange(1, n + 1)).astype(np.uint32)

    off = 0.0 if G_MINUS_MAGM is None else G_MINUS_MAGM
    best = np.full(n, -1, np.int64)
    bsep = np.full(n, np.nan)
    how = np.zeros(n, np.int8)
    o_sid = np.zeros(n, np.int64)
    o_g = np.full(n, np.nan)
    o_src = np.zeros(n, np.int8)        # 0 = DR4、1 = DR3
    o_nc = np.zeros(n, np.int8)

    for base, sub in ((0, None), (4, "g17_dr3"), (8, "g_faint")):
        todo = np.nonzero(how == 0)[0]
        if not len(todo):
            break
        g_sid, g_ra, g_de, g_g, g_pmra, g_pmde = gaia_near(z, sub)
        if not len(g_sid):
            continue
        tree = cKDTree(unit(g_ra, g_de))
        dist, idx = tree.query(unit(ra[todo], de[todo]), k=8, distance_upper_bound=chord(R_ARCSEC))
        found = idx < len(g_sid)
        sep = np.where(found, chord_to_arcsec(np.where(found, dist, 0)), np.inf)
        jj = np.minimum(idx, len(g_sid) - 1)
        gg = np.where(found, g_g[jj], np.nan)
        mt = magm[todo]
        dm = gg - mt[:, None] - off
        mag_ok = np.isnan(mt)[:, None] | (np.abs(dm) < DMAG_MAX) | (G_MINUS_MAGM is None)
        cand = found & mag_ok
        loc = np.zeros(len(todo), np.int8)
        lbest = np.full(len(todo), -1, np.int64)
        lsep = np.full(len(todo), np.nan)

        def put(rows, b, sp, p):
            ok = b >= 0
            lbest[rows[ok]] = b[ok]
            lsep[rows[ok]] = sp[ok]
            loc[rows[ok]] = p

        g = (g_ra, g_de, g_g, g_pmra, g_pmde, off)
        allr = np.arange(len(todo))
        # pass 1: 平均元期で R1_ARCSEC
        put(allr, *cep_pass(a[todo], mt, *g, R1_ARCSEC), 1)
        # pass 2: 2017.5 で、候補の中でスコアのいちばん小さい星
        k = np.where(cand, score(sep, dm), np.inf).argmin(axis=1)
        rows = np.nonzero((loc == 0) & cand.any(axis=1))[0]
        put(rows, jj[rows, k[rows]], sep[rows, k[rows]], 2)
        # pass 3: 平均元期で R_ARCSEC
        rows = np.nonzero(loc == 0)[0]
        if len(rows):
            put(rows, *cep_pass(a[todo[rows]], mt[rows], *g, R_ARCSEC), 3)
        # pass 4: 2017.5 ですぐ近くで、Gaia の方がずっと明るい(UCAC4 の等級の飽和)
        sat = found & (sep < SAT_ARCSEC) & (dm <= -DMAG_MAX)
        sf = sat.argmax(axis=1)
        rows = np.nonzero((loc == 0) & sat.any(axis=1))[0]
        put(rows, jj[rows, sf[rows]], sep[rows, sf[rows]], 4)
        h = loc > 0
        t = todo[h]
        how[t] = loc[h] + base
        best[t] = lbest[h]
        bsep[t] = lsep[h]
        o_sid[t] = g_sid[lbest[h]]
        o_g[t] = g_g[lbest[h]]
        o_src[t] = 1 if sub == "g17_dr3" else 0
        o_nc[t] = cand[h].sum(axis=1)
    # pass 13・14
    todo = np.nonzero(how == 0)[0]
    if len(todo):
        lh, ls, lg, lsp, lsrc = last_passes(a[todo], magm[todo], z, off)
        h = lh > 0
        t = todo[h]
        how[t] = lh[h]
        bsep[t] = lsp[h]
        o_sid[t] = ls[h]
        o_g[t] = lg[h]
        o_src[t] = lsrc[h]
    hit = how > 0
    rows = np.nonzero(hit)[0]
    out = pa.table({
        "key": key[rows], "source_id": o_sid[rows], "src": np.where(o_src[rows] == 1, "dr3", "dr4"),
        "sep_mas": (bsep[rows] * 1000).astype(np.float32),
        "g": o_g[rows].astype(np.float32), "magm": magm[rows].astype(np.float32),
        "pm_ok": pm_ok[rows], "n_cand": o_nc[rows], "pass": how[rows],
    })
    pq.write_table(out, WORK / f"ucac4_map{SUFFIX}" / f"z{z:03d}.parquet")
    miss = np.nonzero(~hit)[0]
    nom = pa.table({
        "key": key[miss], "ra": ra[miss], "dec": de[miss], "pmra": pmra[miss].astype(np.float32),
        "pmdec": pmde[miss].astype(np.float32), "magm": magm[miss].astype(np.float32),
        "objt": a["objt"][miss], "cdf": a["cdf"][miss], "pm_ok": pm_ok[miss], "rnm": a["rnm"][miss],
    })
    pq.write_table(nom, WORK / f"ucac4_nomatch{SUFFIX}" / f"z{z:03d}.parquet")
    return z, n, *[int((how == p).sum()) for p in range(1, 15)]


SUFFIX = ""


def main():
    global HPM, G_MINUS_MAGM, G17, SUFFIX
    HPM = load_hpm()
    sample = "--sample" in sys.argv
    zones = [int(x) for x in sys.argv[1:] if x != "--sample"] or list(range(1, N_ZONE + 1))
    if sample:
        G17, SUFFIX = "g17_sample", "_sample"
    (WORK / f"ucac4_map{SUFFIX}").mkdir(parents=True, exist_ok=True)
    (WORK / f"ucac4_nomatch{SUFFIX}").mkdir(parents=True, exist_ok=True)
    t0 = time.time()
    calib = zones if sample else CALIB_ZONES
    with cf.ProcessPoolExecutor(12, initializer=_init, initargs=(None, G17, SUFFIX)) as ex:
        d = np.concatenate(list(ex.map(calibrate_zone, calib)))
    G_MINUS_MAGM = float(np.median(d))
    print(f"G - magm: {len(d):,} 組で中央値 {G_MINUS_MAGM:+.3f}、1-99% {np.percentile(d, 1):+.2f}..{np.percentile(d, 99):+.2f}"
          f"、±{DMAG_MAX} を外れる組 {(np.abs(d - G_MINUS_MAGM) >= DMAG_MAX).mean() * 100:.2f}%({time.time() - t0:.0f} 秒)", flush=True)
    tot = 0
    hits = np.zeros(14, np.int64)
    with cf.ProcessPoolExecutor(12, initializer=_init, initargs=(G_MINUS_MAGM, G17, SUFFIX)) as ex:
        for z, n, *h in ex.map(match_zone, zones):
            tot += n
            hits += h
            if z % 50 == 0 or len(zones) < 20:
                print(f"z{z:03d}: {n:,} 星中 {sum(h):,} 対応 / 累計 {hits.sum():,}/{tot:,} ({time.time() - t0:.0f} 秒)", flush=True)
    print(f"終わり: {hits.sum():,}/{tot:,} 対応(" + "・".join(f"pass {i + 1} {v:,}" for i, v in enumerate(hits))
          + f")、{time.time() - t0:.0f} 秒")


def _init(gm=None, g17="g17", suffix=""):
    global HPM, G_MINUS_MAGM, G17, SUFFIX
    HPM = load_hpm()
    G_MINUS_MAGM, G17, SUFFIX = gm, g17, suffix


if __name__ == "__main__":
    main()
