"""ステップ 2: HIP と TYC の星表番号を Gaia の星に対応付ける。
DR4 には外部の星表とのクロスマッチ表が無いので、公式の経路(DR3 の best_neighbour → gaiadr4.dr3_neighbourhood → DR4)でつなぐ。
TYC は次の順に探す(出力の via 列):
  bn  = Tycho2tdscMergeBestNeighbour の DR3 の星 → DR4(DR3 → DR4 はステップ 1b の dr3_to_dr4() と同じ条件)。
        その DR3 の星が DR4 に無ければ(ステップ 1b の DR3 だけにある星)、DR3 の星
  pos = 位置での対応付け(best_neighbour に無いか、等級の確認で外れた TYC)。Tycho-2/TDSC の観測元期の位置と、Gaia の固有運動で
        その元期に換算した G < 17 の星を比べ、POS_ARCSEC 以内で等級の合う星を選ぶ(DR4 の星を先に、無ければ DR3 だけにある星)。
        Tycho-2 本体(TDSC 込み)に無い TYC(Tycho-2 の補遺 1・2 と Tycho-1 の星)も、その元期 1991.25 の位置で同じように探す
  pos2 = それでも無い TYC を、半径を POS2_ARCSEC に広げ、等級の差 |G - Tycho 等級| が POS2_DMAG 以下の星が 1 つだけのときに
        その星を選ぶ(DR4 の星を先に、DR4 の候補が無ければ DR3 だけにある星。候補が 2 つ以上なら選ばない)。
        暗い Tycho-2 の星(VT 12 等前後)は位置が 1〜3″ ずれていることがあり、best_neighbour にも pos にも入らないため
SIMBAD にあるが Tycho の星表のどれにも無い TYC の名前(simbad_tyc_extra.csv。3 つ目の数が 0・5・7 のものもある)は、
  simbad = SIMBAD が同定している Gaia DR3 の星 → DR4(無ければ DR3 だけにある星)。DR3 の番号が無いか DR3 → DR4 でつながらなければ、
           SIMBAD の座標から SIMBAD_ARCSEC 以内のいちばん近い G < 17 の星(DR4 → DR3)、それも無ければ SIMBAD の座標
HIP は次の順に探す:
  hip2 = Hipparcos2BestNeighbour の DR3 の星 → DR4(無ければ DR3 だけにある星)
  tyc  = 同じ HIP の Tycho-2/TDSC の行(二重星なら成分ごとに 1 行)の TYC の対応(bn・pos)のうち、いちばん明るい行のもの
  pos2 = それでも無い HIP のうち Hipparcos の 2007 年版に解のある星を、TYC の pos2 と同じ条件で Hp と比べて探す
        (2007 年版に解の無い星は多くが二重星・多重星で、SIMBAD・Occult の同定と合わないことが多いので探さない)
最後に、HIP の二重星を見直す(hip2・tyc は、近い二重星で Hipparcos の位置が指す成分とは別の成分を選ぶことがある):
  dbl = Hipparcos(1997 年版)に二重星・多重星の成分ごとの解(h_dm_com)がある HIP で、上で選んだ星が同じ解の別の成分の星のとき、
        Hipparcos の位置が指す成分(hip_main の AstroRef 欄)の星が G で DBL_DMAG 等以上明るければ、その成分の星にする。
        成分の位置は元期 J1991.25 の成分の解を J2017.5 に換算し、COMP_ARCSEC 以内で G と成分の Hp が合う星を選ぶ。
        等級が近く角距離の小さい連星は、軌道運動のために位置でも等級でも成分を見分けられないので替えない
  hp  = 選んだ星の G が Hp より HP_BAD 等を超えて暗く、Hipparcos の位置から HP_ARCSEC 以内に |G - Hp| ≤ HP_OK の星があれば、その星にする
  AstroRef が * (光中心)の星は替えない(Occult もそのときは伴星を選ぶことが多い)。値は Occult・SIMBAD の同定と比べて決めた
  (dbl 87・hp 9 を替え、Occult が星を挙げている 75 のうち 74 が Occult と同じ星になる(替える前は 0)。SIMBAD は 16 のうち 15。
  DBL_DMAG は 0.3 等だと Occult と食い違う替え方が 2 つ出て、0.5 等だと替える数が 75 に減る)
対応付けた Gaia の星が Tycho-2 の等級(VT、無ければ BT)より暗すぎるものは、別の星に対応付けられたとみて外す
(明るすぎて Gaia に無い星が、近くの暗い星に対応付けられていることがある。G < 17 に無い星は G = 17 とみなす)。
上限は TYC が MAG_GAP、HIP がその HIP の Tycho-2/TDSC の行のいちばん明るい等級と比べて HIP_GAP(hip2)・HIP_TYC_GAP(tyc。
主星の行が Gaia に対応付けられず伴星の行だけが残ったものを外す)。値は、Occult(Gaia DR3 版)の HIP・TYC の対応との一致で決めた
(TYC はこれより絞ると Occult と合う対応の方が多く外れる。HIP は 2 等で 21 件外れ、うち 18 件が Occult と食い違う対応。
tyc は 1 等で 294 件外れ、うち 272 件が食い違う対応)。pos2 の半径と等級の差も、元の星表の位置になっていた星
(TYC 20,078・HIP 537)で SIMBAD・Occult の同定と比べて決めた(4″・1.5 等で、同定のある星の 98% が同じ星を選ぶ。
Tycho-2 8,431 対 160、Tycho-1 595 対 15、Hipparcos 2007 年版 81 対 4。2007 年版に解の無い HIP は 60 対 17)。
どれでも Gaia に対応付けられない星は、元の星表の位置を固有運動で J2017.5 に換算して「Gaia の位置でない星」として入れる
(HIP は Hipparcos の 2007 年版、無ければ 1997 年版。TYC は Tycho-2/TDSC、補遺 1(Hipparcos か Tycho-1 の値)、補遺 2・Tycho-1)。
ステップ 1・1b の後に実行する。
出力(work\\): hip_map.parquet(hip, source_id, src, via, g)・tyc_map.parquet(tyc1, tyc2, tyc3, source_id, src, via, g)・
hiptyc_fallback.parquet(kind, key, ra, dec, pmra, pmdec, mag, src)。map の src は "dr4" か "dr3"(source_id がどちらの番号か)、
fallback の src は位置の出典(zgaia.SRC の "hip2"・"hip1"・"tycho2"・"tycho1"・"simbad")"""
import csv
from pathlib import Path
import time
import warnings

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
from scipy.spatial import cKDTree

import catalogs
import zgaia as Z
from astro import chord, chord_to_arcsec, propagate, unit
from common import GAIA_EPOCH, N_ZONE, RAW, WORK, ZONE_DEG, duck, posix

MAG_GAP = 3.0       # TYC: G - Tycho-2 の等級 がこれを超える対応は外す
HIP_GAP = 2.0       # HIP(hip2): G - その HIP の行のいちばん明るい Tycho 等級 の上限
HIP_TYC_GAP = 1.0   # HIP(tyc): 同じく
POS_ARCSEC = 1.0    # 位置での対応付けの半径(Tycho-2/TDSC の観測元期で比べる)
POS_DMIN = -4.0     # 位置での対応付けの G - Tycho 等級 の下限(赤い星は G がずっと明るい)
SCORE_R = 0.3       # 候補を選ぶスコアのスケール: 角距離 [″]
SCORE_M = 1.0       # 同じく等級の差 [等]
POS2_ARCSEC = 4.0   # pos2: 広げた半径(星表の観測元期で比べる)
POS2_DMAG = 1.5     # pos2: |G - 星表の等級| の上限
SIMBAD_ARCSEC = 1.0  # SIMBAD にだけある TYC: SIMBAD の座標(元期 2000 とみなす)からの半径
DBL_DMAG = 0.4      # dbl: Hipparcos の位置が指す成分の星が、選んだ星よりこれ以上明るければ替える
COMP_ARCSEC = 1.5   # dbl: 成分の位置と Gaia の星の差の上限
COMP_DMAG = 2.0     # dbl: |G - 成分の Hp| の上限
HP_ARCSEC = 1.0     # hp: Hipparcos の位置から探す半径
HP_OK = 0.5         # hp: |G - Hp| がこれ以内の星を探す
HP_BAD = 1.0        # hp: 選んだ星の G が Hp よりこれを超えて暗いとき
SIMBAD_TYC = Path(__file__).with_name("simbad_tyc_extra.csv")


def simbad_tyc():
    """simbad_tyc_extra.csv: tyc1, tyc2, tyc3, dr3(無ければ -1), ra, dec。"""
    with open(SIMBAD_TYC, encoding="utf-8") as f:
        rows = [r for r in csv.DictReader(line for line in f if not line.startswith("#"))]
    out = {k: np.array([int(r[k]) for r in rows], np.int64) for k in ("tyc1", "tyc2", "tyc3")}
    out["dr3"] = np.array([int(r["dr3"]) if r["dr3"] else -1 for r in rows], np.int64)
    out["ra"] = np.array([float(r["ra"]) for r in rows])
    out["dec"] = np.array([float(r["dec"]) for r in rows])
    return out


def dr3n_files():
    vf = RAW / "dr3_neighbourhood" / "_verified.txt"
    rels = [r for r in vf.read_text(encoding="utf-8").split() if r.endswith(".parquet")]
    return [posix(RAW / "dr3_neighbourhood" / r) for r in rels]


warnings.filterwarnings("ignore", message="Arrow output on a DB-API result")


def load_zone(sub, z):
    """work\\<sub>\\zone=z の星(source_id, ra, dec, g, pmra, pmdec)。無ければ None。"""
    files = sorted((WORK / sub / f"zone={z}").glob("*.parquet"))
    if not files:
        return None
    t = pq.read_table([str(f) for f in files], columns=["source_id", "ra", "dec", "g", "pmra", "pmdec"])
    return [t.column(k).to_numpy(zero_copy_only=False) for k in ("source_id", "ra", "dec", "g", "pmra", "pmdec")]


def near_zones(sub, z):
    parts = [p for p in (load_zone(sub, zz) for zz in (z - 1, z, z + 1) if 1 <= zz <= N_ZONE) if p is not None]
    if not parts:
        return None
    sid, ra, de, g, pmra, pmde = (np.concatenate([p[k] for p in parts]) for k in range(6))
    return sid, ra, de, g.astype(np.float64), np.nan_to_num(pmra.astype(np.float64)), np.nan_to_num(pmde.astype(np.float64))


def pos_match(ra, de, ep, mag, cand, off):
    """位置での対応付け。ra, de は観測元期 ep の位置、mag は Tycho 等級。cand は near_zones の返り値。
    返り値: 星ごとの候補の番号(無ければ -1)と角距離 [″]。"""
    n = len(ra)
    best = np.full(n, -1, np.int64)
    bsep = np.full(n, np.nan)
    if cand is None or not len(cand[0]) or not n:
        return best, bsep
    sid, g_ra, g_de, g_g, g_pmra, g_pmde = cand
    ref = float(np.median(ep))
    gra, gde = propagate(g_ra, g_de, g_pmra, g_pmde, ref - GAIA_EPOCH)
    # 観測元期は ref から ±2 年ほど。速く動く星(2″/年まで)も入るように広めに探し、各星の元期で測り直す
    d, idx = cKDTree(unit(gra, gde)).query(unit(ra, de), k=16, distance_upper_bound=chord(POS_ARCSEC + 4.0))
    f = idx < len(sid)
    j = np.minimum(idx, len(sid) - 1)
    qa, qd = propagate(gra[j], gde[j], g_pmra[j], g_pmde[j], (ep - ref)[:, None])
    sep = np.where(f, chord_to_arcsec(np.linalg.norm(unit(qa.ravel(), qd.ravel()).reshape(n, -1, 3)
                                                     - unit(ra, de)[:, None, :], axis=2)), np.inf)
    dm = g_g[j] - mag[:, None]
    ok = (sep < POS_ARCSEC) & (np.isnan(mag)[:, None] | ((dm > POS_DMIN) & (dm <= MAG_GAP)))
    so = np.where(ok, (sep / SCORE_R) ** 2 + np.where(np.isnan(dm), 0.0, (dm - off) / SCORE_M) ** 2, np.inf)
    k = so.argmin(axis=1)
    r = np.arange(n)
    h = np.isfinite(so[r, k])
    best[h] = j[r, k][h]
    bsep[h] = sep[r, k][h]
    return best, bsep


def wide_match(ra, de, ep, mag, cand):
    """pos2 の位置での対応付け。POS2_ARCSEC 以内で |G - mag| ≤ POS2_DMAG の候補が 1 つだけならその星。
    返り値: 星ごとの候補の番号(無ければ -1)、角距離 [″]、条件に合う候補の数。"""
    n = len(ra)
    best = np.full(n, -1, np.int64)
    bsep = np.full(n, np.nan)
    nok = np.zeros(n, np.int64)
    if cand is None or not len(cand[0]) or not n:
        return best, bsep, nok
    sid, g_ra, g_de, g_g, g_pmra, g_pmde = cand
    ref = float(np.median(ep))
    gra, gde = propagate(g_ra, g_de, g_pmra, g_pmde, ref - GAIA_EPOCH)
    d, idx = cKDTree(unit(gra, gde)).query(unit(ra, de), k=24, distance_upper_bound=chord(POS2_ARCSEC + 4.0))
    f = idx < len(sid)
    j = np.minimum(idx, len(sid) - 1)
    qa, qd = propagate(gra[j], gde[j], g_pmra[j], g_pmde[j], (ep - ref)[:, None])
    sep = np.where(f, chord_to_arcsec(np.linalg.norm(unit(qa.ravel(), qd.ravel()).reshape(n, -1, 3)
                                                     - unit(ra, de)[:, None, :], axis=2)), np.inf)
    ok = (sep < POS2_ARCSEC) & (np.abs(g_g[j] - mag[:, None]) <= POS2_DMAG)
    nok = ok.sum(axis=1)
    k = ok.argmax(axis=1)
    r = np.arange(n)
    one = nok == 1
    best[one] = j[r, k][one]
    bsep[one] = sep[r, k][one]
    return best, bsep, nok


def wide_pass(ra, de, ep, mag):
    """pos2 を全部の星に。DR4 の星で探し、DR4 に候補が無い星だけ DR3 だけにある星で探す。
    返り値: source_id(無ければ -1)、src、G、角距離 [mas]、DR4 で候補が 2 つ以上あって選ばなかったか。"""
    n = len(ra)
    sid = np.full(n, -1, np.int64)
    src = np.full(n, "", dtype="<U3")
    g = np.full(n, np.nan)
    sep = np.full(n, np.nan)
    amb = np.zeros(n, bool)
    zone = np.clip(np.floor((de + 90) / ZONE_DEG).astype(np.int64) + 1, 1, N_ZONE)
    for z in np.unique(zone):
        todo = np.nonzero(zone == z)[0]
        for sub, s in (("g17", "dr4"), ("g17_dr3", "dr3")):
            if not len(todo):
                break
            cand = near_zones(sub, z)
            b, sp, nok = wide_match(ra[todo], de[todo], ep[todo], mag[todo], cand)
            h = b >= 0
            sid[todo[h]] = cand[0][b[h]]
            src[todo[h]] = s
            g[todo[h]] = cand[3][b[h]]
            sep[todo[h]] = sp[h] * 1000
            amb[todo[nok > 1]] = True
            todo = todo[nok == 0]
    return sid, src, g, sep, amb


def gaia_near(ra, de, radius):
    """J2017.5 の位置 (ra, de) から radius″ 以内の G < 17 の星(DR4 と DR3 だけにある星)。
    返り値: 点の番号・source_id・src・G・角距離 [″] の配列。"""
    got = ([], [], [], [], [])
    zone = np.clip(np.floor((de + 90) / ZONE_DEG).astype(np.int64) + 1, 1, N_ZONE)
    for z in np.unique(zone):
        q = np.nonzero(zone == z)[0]
        pts = unit(ra[q], de[q])
        for sub, s in (("g17", "dr4"), ("g17_dr3", "dr3")):
            cand = near_zones(sub, z)
            if cand is None or not len(cand[0]):
                continue
            cu = unit(cand[1], cand[2])
            for qi, hs in zip(q, cKDTree(cu).query_ball_point(pts, chord(radius))):
                for j in hs:
                    got[0].append(qi)
                    got[1].append(cand[0][j])
                    got[2].append(s)
                    got[3].append(cand[3][j])
                    got[4].append(chord_to_arcsec(np.linalg.norm(cu[j] - unit(ra[qi:qi + 1], de[qi:qi + 1])[0])))
    return (np.array(got[0], np.int64), np.array(got[1], np.int64), np.array(got[2], dtype="<U3"),
            np.array(got[3], np.float64), np.array(got[4], np.float64))


def hip_doubles(hm):
    """HIP の二重星の見直し(dbl・hp)。hm は hip_map の列(numpy)で、その場で書き換える。返り値: 替えた数 (dbl, hp)。"""
    H = catalogs.hip_main()
    C = catalogs.hip_dm_com()
    hrow = {int(h): i for i, h in enumerate(H["hip"])}
    row = {int(h): i for i, h in enumerate(hm["hip"])}
    # 成分の位置を J2017.5 へ(固有運動の無い成分は、その HIP の固有運動)
    ci = np.array([hrow[int(h)] for h in C["hip"]])
    pmra = np.where(np.isnan(C["pmra"]), H["pmra"][ci], C["pmra"])
    pmde = np.where(np.isnan(C["pmdec"]), H["pmdec"][ci], C["pmdec"])
    cra, cde = propagate(C["ra"], C["dec"], np.nan_to_num(pmra), np.nan_to_num(pmde), GAIA_EPOCH - catalogs.EPOCH)
    qi, qs, qsrc, qg, qsep = gaia_near(cra, cde, COMP_ARCSEC)
    dm = qg - C["hp"][qi]
    score = np.where(np.abs(dm) <= COMP_DMAG, (qsep / SCORE_R) ** 2 + (dm / SCORE_M) ** 2, np.inf)
    best = {}
    for k in np.argsort(score):
        if np.isfinite(score[k]) and int(qi[k]) not in best:
            best[int(qi[k])] = (qsrc[k], int(qs[k]), float(qg[k]))
    sols = {}
    for k in range(len(C["hip"])):
        sols.setdefault((C["ccdm"][k], int(C["sol"][k])), []).append(k)
    n_dbl = 0
    for ks in sols.values():
        for h in {int(C["hip"][k]) for k in ks}:
            own = {C["comp"][k]: k for k in ks if int(C["hip"][k]) == h}
            ref = H["astroref"][hrow[h]]
            if len(own) < 2 or ref not in own or own[ref] not in best or h not in row:
                continue
            r = row[h]
            cur = (hm["src"][r], int(hm["source_id"][r]))
            new = best[own[ref]]
            others = {best[k][:2] for k in ks if k in best and k != own[ref]}
            if new[:2] != cur and cur in others and new[2] <= hm["g"][r] - DBL_DMAG:
                hm["src"][r], hm["source_id"][r], hm["g"][r], hm["via"][r] = new[0], new[1], new[2], "dbl"
                n_dbl += 1
    # hp: 選んだ星が Hp より暗すぎるとき、Hipparcos の位置のそばの Hp に合う星
    h2 = catalogs.hip2()
    p2 = {int(h): i for i, h in enumerate(h2["hip"])}
    pos = []
    for r, h in enumerate(hm["hip"]):
        h = int(h)
        if h in p2:
            i = p2[h]
            pos.append((r, h2["ra"][i], h2["dec"][i], h2["pmra"][i], h2["pmdec"][i], h2["hp"][i]))
        else:
            i = hrow[h]
            pos.append((r, H["ra"][i], H["dec"][i], H["pmra"][i], H["pmdec"][i], H["hp"][i]))
    pr, pra, pde, ppa, ppd, php = (np.array(c) for c in zip(*pos))
    pr = pr.astype(np.int64)
    sel = np.isfinite(pra) & (hm["g"][pr] - php > HP_BAD)
    pr, php = pr[sel], php[sel]
    ra17, de17 = propagate(pra[sel], pde[sel], np.nan_to_num(ppa[sel]), np.nan_to_num(ppd[sel]), GAIA_EPOCH - catalogs.EPOCH)
    qi, qs, qsrc, qg, qsep = gaia_near(ra17, de17, HP_ARCSEC)
    n_hp = 0
    for k in np.argsort(qsep):
        r = int(pr[qi[k]])
        if hm["via"][r] == "hp" or abs(qg[k] - php[qi[k]]) > HP_OK:
            continue
        hm["src"][r], hm["source_id"][r], hm["g"][r], hm["via"][r] = qsrc[k], int(qs[k]), float(qg[k]), "hp"
        n_hp += 1
    return n_dbl, n_hp


def main():
    t0 = time.time()
    con = duck()
    hip_csv = posix(RAW / "hip_tyc_dr3" / "Hipparcos2BestNeighbour.csv.gz")
    tyc_csv = posix(RAW / "hip_tyc_dr3" / "Tycho2tdscMergeBestNeighbour.csv.gz")
    merge_csv = posix(RAW / "tycho2tdsc_merge" / "Tycho2tdscMerge.csv.gz")
    con.execute(f"""CREATE TEMP TABLE hip3 AS SELECT source_id AS dr3, CAST(original_ext_source_id AS INTEGER) AS hip,
                    angular_distance FROM read_csv('{hip_csv}', comment = '#', header = true)""")
    con.execute(f"""CREATE TEMP TABLE tyc3 AS SELECT source_id AS dr3,
                    CAST(split_part(original_ext_source_id, '-', 1) AS INTEGER) AS tyc1,
                    CAST(split_part(original_ext_source_id, '-', 2) AS INTEGER) AS tyc2,
                    CAST(split_part(original_ext_source_id, '-', 3) AS INTEGER) AS tyc3
                    FROM read_csv('{tyc_csv}', comment = '#', header = true, all_varchar = true)""")
    con.execute(f"""CREATE TEMP TABLE merge AS SELECT
                    CAST(tyc1 AS INTEGER) AS tyc1, CAST(tyc2 AS INTEGER) AS tyc2, CAST(tyc3 AS INTEGER) AS tyc3,
                    TRY_CAST(hip AS INTEGER) AS hip,
                    CAST(ra AS DOUBLE) AS ra, CAST(dec AS DOUBLE) AS dec,
                    TRY_CAST(ra_mdeg AS DOUBLE) AS ra_mdeg, TRY_CAST(de_mdeg AS DOUBLE) AS de_mdeg,
                    TRY_CAST(pm_ra AS DOUBLE) AS pm_ra, TRY_CAST(pm_de AS DOUBLE) AS pm_de,
                    TRY_CAST(ep_ra1990 AS DOUBLE) AS ep_ra1990, TRY_CAST(ep_de1990 AS DOUBLE) AS ep_de1990,
                    TRY_CAST(bt_mag AS DOUBLE) AS bt, TRY_CAST(vt_mag AS DOUBLE) AS vt
                    FROM read_csv('{merge_csv}', comment = '#', header = true, all_varchar = true)""")
    print("HIP→DR3 {:,}、TYC→DR3 {:,}、Tycho-2/TDSC {:,}".format(
        *[con.execute(f"SELECT count(*) FROM {t}").fetchone()[0] for t in ("hip3", "tyc3", "merge")]), flush=True)

    # Tycho-2 本体(TDSC 込み)に無い TYC: 補遺 1・補遺 2・Tycho-1 の順に使う(位置は元期 1991.25)
    m0 = con.execute("SELECT tyc1, tyc2, tyc3 FROM merge").fetchnumpy()
    have = np.unique(Z.tyc_key(m0["tyc1"], m0["tyc2"], m0["tyc3"]).astype(np.int64))
    ext = {k: [] for k in ("tyc1", "tyc2", "tyc3", "ra", "dec", "pmra", "pmdec", "vt", "mag", "hip", "src")}
    for name, d in (("補遺 1", catalogs.tycho2_suppl(1)), ("補遺 2", catalogs.tycho2_suppl(2)), ("Tycho-1", catalogs.tycho1())):
        k = Z.tyc_key(d["tyc1"], d["tyc2"], d["tyc3"]).astype(np.int64)
        _, first = np.unique(k, return_index=True)
        sel = first[~np.isin(k[first], have)]
        have = np.union1d(have, k[sel])
        for c in ("tyc1", "tyc2", "tyc3", "ra", "dec", "pmra", "pmdec", "vt", "hip"):
            ext[c].append(d[c][sel])
        ext["mag"].append(np.where(np.isnan(d["vt"][sel]), d["bt"][sel], d["vt"][sel]))
        flag = d["flag"][sel] if "flag" in d else np.full(len(sel), "T")
        ext["src"].append(np.where(flag == "H", "hip1", "tycho1"))
        print(f"{name}: Tycho-2 本体に無い TYC {len(sel):,}", flush=True)
    ext = {k: np.concatenate(v) for k, v in ext.items()}
    con.register("ext_t", pa.table({"tyc1": ext["tyc1"].astype(np.int32), "tyc2": ext["tyc2"].astype(np.int32),
                                    "tyc3": ext["tyc3"].astype(np.int32),
                                    "hip": pa.array(np.where(ext["hip"] > 0, ext["hip"], 0).astype(np.int32), mask=ext["hip"] <= 0),
                                    "mag": ext["mag"]}))

    # SIMBAD にだけある TYC
    sx = simbad_tyc()
    sx_key = Z.tyc_key(sx["tyc1"], sx["tyc2"], sx["tyc3"]).astype(np.int64)
    assert not np.isin(sx_key, have).any()
    con.register("simx", pa.table({"tyc1": sx["tyc1"].astype(np.int32), "tyc2": sx["tyc2"].astype(np.int32),
                                   "tyc3": sx["tyc3"].astype(np.int32),
                                   "dr3": pa.array(np.maximum(sx["dr3"], 0), mask=sx["dr3"] < 0)}))
    print(f"SIMBAD にだけある TYC {len(sx_key):,}(Gaia DR3 の番号あり {int((sx['dr3'] >= 0).sum()):,})", flush=True)

    # DR3 → DR4(必要な DR3 の番号だけ。ステップ 1b と同じ条件)
    con.execute("""
        CREATE TEMP TABLE need AS SELECT DISTINCT dr3 FROM (SELECT dr3 FROM hip3 UNION ALL SELECT dr3 FROM tyc3
                                                             UNION ALL SELECT dr3 FROM simx WHERE dr3 IS NOT NULL)
    """)
    import stage1b_dr3
    stage1b_dr3.dr3_to_dr4(con, "need", "d34all")
    con.execute("CREATE TEMP TABLE d34 AS SELECT dr3, dr4 AS source_id FROM d34all WHERE ok")
    print("DR3→DR4 {:,}、{:.0f} 秒".format(con.execute("SELECT count(*) FROM d34").fetchone()[0], time.time() - t0), flush=True)

    # DR4 の G(ステップ 1 の G < 17 に無ければ 17 とみなす)、DR3 だけにある星(ステップ 1b)、Tycho-2 の等級
    g17 = posix(WORK / "g17") + "/*/*.parquet"
    con.execute(f"""CREATE TEMP TABLE gmag AS SELECT source_id, g FROM read_parquet('{g17}', hive_partitioning = false)
                    SEMI JOIN d34 USING (source_id)""")
    con.execute(f"""CREATE TEMP TABLE dr3only AS SELECT source_id AS dr3, g
                    FROM read_parquet('{posix(WORK / "g17_dr3")}/*/*.parquet', hive_partitioning = false)""")
    con.execute("""CREATE TEMP TABLE tmag AS SELECT tyc1, tyc2, tyc3, hip, coalesce(vt, bt) AS mag FROM merge
                    UNION ALL SELECT tyc1, tyc2, tyc3, hip, mag FROM ext_t""")
    # best_neighbour の DR3 の星 → DR4、無ければ DR3 だけにある星
    target = """CASE WHEN d34.dr3 IS NOT NULL THEN 'dr4' WHEN o.dr3 IS NOT NULL THEN 'dr3' END AS src,
                CASE WHEN d34.dr3 IS NOT NULL THEN d34.source_id ELSE o.dr3 END AS source_id,
                CASE WHEN d34.dr3 IS NOT NULL THEN coalesce(gm.g, 17.0) ELSE o.g END AS g"""
    joins = """LEFT JOIN d34 ON d34.dr3 = x.dr3 LEFT JOIN gmag gm ON gm.source_id = d34.source_id
               LEFT JOIN dr3only o ON o.dr3 = x.dr3"""
    con.execute(f"""CREATE TEMP TABLE tyc_bn AS
        SELECT x.tyc1, x.tyc2, x.tyc3, {target}, tm.mag AS tmag
        FROM tyc3 x {joins}
        LEFT JOIN tmag tm ON tm.tyc1 = x.tyc1 AND tm.tyc2 = x.tyc2 AND tm.tyc3 = x.tyc3
        WHERE d34.dr3 IS NOT NULL OR o.dr3 IS NOT NULL""")
    s = con.execute(f"""SELECT count(*), sum(CASE WHEN src = 'dr3' THEN 1 ELSE 0 END),
                               sum(CASE WHEN g - tmag > {MAG_GAP} THEN 1 ELSE 0 END) FROM tyc_bn""").fetchone()
    print(f"TYC(best_neighbour): {s[0]:,}(うち DR3 だけにある星 {s[1]:,})、G が {MAG_GAP} 等を超えて暗いので外す {s[2]:,}", flush=True)
    con.execute(f"DELETE FROM tyc_bn WHERE g - tmag > {MAG_GAP}")
    off = con.execute("SELECT median(g - tmag) FROM tyc_bn WHERE src = 'dr4' AND g < 17").fetchone()[0]
    print(f"  G - Tycho 等級の中央値 {off:+.3f}", flush=True)

    # 位置での対応付け(best_neighbour で対応付けられなかった TYC)
    rest = con.execute("""
        SELECT m.tyc1, m.tyc2, m.tyc3, m.ra, m.dec, 1990 + coalesce(m.ep_ra1990, 1.25) AS ep, coalesce(m.vt, m.bt) AS mag
        FROM merge m ANTI JOIN tyc_bn b USING (tyc1, tyc2, tyc3)
    """).fetchnumpy()
    rest = {k: np.ma.filled(np.ma.asarray(v).astype(np.float64 if k in ("ra", "dec", "ep", "mag") else np.int64),
                            np.nan if k in ("ra", "dec", "ep", "mag") else -1) for k, v in rest.items()}
    for k in ("tyc1", "tyc2", "tyc3", "ra", "dec", "mag"):
        rest[k] = np.concatenate([rest[k], ext[k]])
    rest["ep"] = np.concatenate([rest["ep"], np.full(len(ext["ra"]), catalogs.EPOCH)])
    zone = np.clip(np.floor((rest["dec"] + 90) / ZONE_DEG).astype(np.int64) + 1, 1, N_ZONE)
    res = {"tyc1": [], "tyc2": [], "tyc3": [], "source_id": [], "src": [], "g": [], "sep_mas": []}
    left = []
    for z in np.unique(zone):
        rows = np.nonzero(zone == z)[0]
        todo = rows
        for sub, src in (("g17", "dr4"), ("g17_dr3", "dr3")):
            if not len(todo):
                break
            cand = near_zones(sub, z)
            b, sp = pos_match(rest["ra"][todo], rest["dec"][todo], rest["ep"][todo], rest["mag"][todo], cand, off)
            h = b >= 0
            for k in ("tyc1", "tyc2", "tyc3"):
                res[k].append(rest[k][todo[h]])
            res["source_id"].append(cand[0][b[h]] if h.any() else np.empty(0, np.int64))
            res["src"].append(np.full(int(h.sum()), src))
            res["g"].append(cand[3][b[h]] if h.any() else np.empty(0))
            res["sep_mas"].append(sp[h] * 1000)
            todo = todo[~h]
        left.append(todo)
    pos = pa.table({k: np.concatenate(v) for k, v in res.items()})
    print("TYC(位置): {:,} 星のうち {:,} を対応付けた(DR4 {:,}・DR3 {:,})、{:.0f} 秒".format(
        len(rest["ra"]), pos.num_rows, int((pos.column("src").to_numpy(zero_copy_only=False) == "dr4").sum()),
        int((pos.column("src").to_numpy(zero_copy_only=False) == "dr3").sum()), time.time() - t0), flush=True)
    con.register("tyc_pos", pos)
    # pos2: 半径を広げ、等級の合う候補が 1 つだけの星
    left = np.concatenate(left)
    w_sid, w_src, w_g, w_sep, w_amb = wide_pass(rest["ra"][left], rest["dec"][left], rest["ep"][left], rest["mag"][left])
    h = w_sid >= 0
    pos2 = pa.table({"tyc1": rest["tyc1"][left][h], "tyc2": rest["tyc2"][left][h], "tyc3": rest["tyc3"][left][h],
                     "source_id": w_sid[h], "src": w_src[h], "g": w_g[h], "sep_mas": w_sep[h]})
    print(f"TYC(pos2): {len(left):,} 星のうち {int(h.sum()):,} を対応付けた(DR4 {int((w_src[h] == 'dr4').sum()):,}・"
          f"DR3 {int((w_src[h] == 'dr3').sum()):,})、候補が 2 つ以上で選ばない {int(w_amb.sum()):,}、{time.time() - t0:.0f} 秒", flush=True)
    con.register("tyc_pos2", pos2)
    # SIMBAD にだけある TYC: SIMBAD の Gaia DR3 の星 → DR4(無ければ DR3 だけにある星)、だめなら SIMBAD の座標のそばの星
    con.execute(f"""CREATE TEMP TABLE tyc_sim AS SELECT x.tyc1, x.tyc2, x.tyc3, {target}
                    FROM simx x {joins} WHERE d34.dr3 IS NOT NULL OR o.dr3 IS NOT NULL""")
    got = con.execute("SELECT tyc1, tyc2, tyc3 FROM tyc_sim").fetchnumpy()
    left_s = np.nonzero(~np.isin(sx_key, Z.tyc_key(got["tyc1"], got["tyc2"], got["tyc3"]).astype(np.int64)))[0]
    sres = {"tyc1": [], "tyc2": [], "tyc3": [], "source_id": [], "src": [], "g": []}
    for i in left_s:
        z = int(np.clip(np.floor((sx["dec"][i] + 90) / ZONE_DEG) + 1, 1, N_ZONE))
        for sub, src in (("g17", "dr4"), ("g17_dr3", "dr3")):
            c = near_zones(sub, z)
            if c is None:
                continue
            a, d = propagate(c[1], c[2], np.nan_to_num(c[4]), np.nan_to_num(c[5]), 2000.0 - GAIA_EPOCH)
            dist, j = cKDTree(unit(a, d)).query(unit(sx["ra"][i:i + 1], sx["dec"][i:i + 1]), k=1,
                                                distance_upper_bound=chord(SIMBAD_ARCSEC))
            if j[0] < len(a):
                for k in ("tyc1", "tyc2", "tyc3"):
                    sres[k].append(sx[k][i])
                sres["source_id"].append(c[0][j[0]]), sres["src"].append(src), sres["g"].append(c[3][j[0]])
                break
    con.register("tyc_sim2", pa.table({"tyc1": np.array(sres["tyc1"], np.int32), "tyc2": np.array(sres["tyc2"], np.int32),
                                       "tyc3": np.array(sres["tyc3"], np.int32), "source_id": np.array(sres["source_id"], np.int64),
                                       "src": np.array(sres["src"], dtype=str), "g": np.array(sres["g"], np.float64)}))
    print(f"TYC(SIMBAD): Gaia DR3 の番号から {len(got['tyc1']):,}、座標から {len(sres['tyc1']):,}、"
          f"SIMBAD の座標のまま {len(left_s) - len(sres['tyc1']):,}", flush=True)
    con.execute("""CREATE TEMP TABLE tyc_map AS
        SELECT tyc1, tyc2, tyc3, source_id, src, 'bn' AS via, CAST(g AS DOUBLE) AS g FROM tyc_bn
        UNION ALL SELECT tyc1, tyc2, tyc3, source_id, src, 'pos' AS via, CAST(g AS DOUBLE) AS g FROM tyc_pos
        UNION ALL SELECT tyc1, tyc2, tyc3, source_id, src, 'pos2' AS via, CAST(g AS DOUBLE) AS g FROM tyc_pos2
        UNION ALL SELECT tyc1, tyc2, tyc3, source_id, src, 'simbad' AS via, CAST(g AS DOUBLE) AS g FROM tyc_sim
        UNION ALL SELECT tyc1, tyc2, tyc3, source_id, src, 'simbad' AS via, CAST(g AS DOUBLE) AS g FROM tyc_sim2""")

    # HIP
    con.execute(f"""CREATE TEMP TABLE hip_a AS
        SELECT x.hip, {target}, (SELECT min(mag) FROM tmag WHERE tmag.hip = x.hip) AS hmag
        FROM hip3 x {joins} WHERE d34.dr3 IS NOT NULL OR o.dr3 IS NOT NULL""")
    print("HIP(hip2): {:,}、G が {} 等を超えて暗いので外す {:,}".format(
        con.execute("SELECT count(*) FROM hip_a").fetchone()[0], HIP_GAP,
        con.execute(f"SELECT count(*) FROM hip_a WHERE g - hmag > {HIP_GAP}").fetchone()[0]), flush=True)
    con.execute(f"DELETE FROM hip_a WHERE g - hmag > {HIP_GAP}")
    # hip2 が無い HIP は、同じ HIP の Tycho-2/TDSC の行(二重星なら成分ごとに 1 行)の対応を使う。
    # 主星の行が Gaia に対応付けられず伴星の行だけが残ることがあるので、Gaia の星の G を、その HIP の行のいちばん明るい
    # Tycho 等級と比べて HIP_TYC_GAP 等より暗いものは外し、残りからいちばん明るい行を選ぶ
    con.execute("""CREATE TEMP TABLE hip_b AS
        SELECT m.hip, t.source_id, t.src, t.g, m.tyc3, m.mag AS tmag,
               (SELECT min(mag) FROM tmag WHERE tmag.hip = m.hip) AS hmag
        FROM tmag m JOIN tyc_map t USING (tyc1, tyc2, tyc3)
        WHERE m.hip IS NOT NULL AND m.hip NOT IN (SELECT hip FROM hip_a) AND t.via <> 'pos2'""")
    print("HIP(tyc): G が {} 等を超えて暗いので外す行 {:,}".format(
        HIP_TYC_GAP, con.execute(f"SELECT count(*) FROM hip_b WHERE g - hmag > {HIP_TYC_GAP}").fetchone()[0]), flush=True)
    con.execute(f"""CREATE TEMP TABLE hip_map AS
        SELECT hip, source_id, src, 'hip2' AS via, CAST(g AS DOUBLE) AS g FROM hip_a
        UNION ALL
        SELECT hip, source_id, src, 'tyc' AS via, CAST(g AS DOUBLE) AS g FROM (
            SELECT *, row_number() OVER (PARTITION BY hip ORDER BY coalesce(tmag, 99.0), tyc3) AS rn
            FROM hip_b WHERE g - hmag <= {HIP_TYC_GAP} OR hmag IS NULL) WHERE rn = 1""")
    # HIP の pos2: Hipparcos の 2007 年版に解のある星だけ
    h2 = catalogs.hip2()
    hm = con.execute("SELECT hip FROM hip_map").fetchnumpy()["hip"].astype(np.int64)
    sel = ~np.isin(h2["hip"], hm)
    w_sid, w_src, w_g, w_sep, w_amb = wide_pass(h2["ra"][sel], h2["dec"][sel], np.full(int(sel.sum()), catalogs.EPOCH),
                                                h2["hp"][sel].astype(np.float64))
    h = w_sid >= 0
    print(f"HIP(pos2): {int(sel.sum()):,} 星のうち {int(h.sum()):,} を対応付けた、候補が 2 つ以上で選ばない {int(w_amb.sum()):,}", flush=True)
    con.register("hip_pos2", pa.table({"hip": h2["hip"][sel][h].astype(np.int32), "source_id": w_sid[h], "src": w_src[h], "g": w_g[h]}))
    con.execute("INSERT INTO hip_map SELECT hip, source_id, src, 'pos2' AS via, CAST(g AS DOUBLE) AS g FROM hip_pos2")
    # HIP の二重星の見直し
    t = con.execute("SELECT hip, source_id, src, via, g FROM hip_map").fetchnumpy()
    hm = {"hip": np.asarray(t["hip"], dtype=np.int64), "source_id": np.asarray(t["source_id"], dtype=np.int64),
          "src": np.asarray(t["src"], dtype="<U3"), "via": np.asarray(t["via"], dtype="<U6"),
          "g": np.asarray(t["g"], dtype=np.float64)}
    n_before = len(hm["hip"]) - len(np.unique(np.char.add(hm["src"], hm["source_id"].astype(str))))
    n_dbl, n_hp = hip_doubles(hm)
    n_after = len(hm["hip"]) - len(np.unique(np.char.add(hm["src"], hm["source_id"].astype(str))))
    print(f"HIP の二重星の見直し: dbl {n_dbl:,}、hp {n_hp:,}(ほかの HIP と同じ星を指す HIP {n_before:,} → {n_after:,})", flush=True)
    con.execute("DROP TABLE hip_map")
    con.register("hip_map_fixed", pa.table({"hip": hm["hip"].astype(np.int32), "source_id": hm["source_id"].astype(np.int64),
                                            "src": hm["src"].astype(str), "via": hm["via"].astype(str), "g": hm["g"]}))
    con.execute("CREATE TEMP TABLE hip_map AS SELECT * FROM hip_map_fixed")
    con.execute(f"COPY tyc_map TO '{posix(WORK / 'tyc_map.parquet')}' (FORMAT parquet)")
    con.execute(f"COPY hip_map TO '{posix(WORK / 'hip_map.parquet')}' (FORMAT parquet)")
    for name in ("tyc_map", "hip_map"):
        rows = con.execute(f"SELECT via, src, count(*) FROM {name} GROUP BY ALL ORDER BY ALL").fetchall()
        print(f"{name}: " + "、".join(f"{v}/{s} {n:,}" for v, s, n in rows), flush=True)

    # ---- Gaia に対応付けられなかった星は、元の星表の位置を J2017.5 に換算して入れる
    tm = con.execute("SELECT tyc1, tyc2, tyc3 FROM tyc_map").fetchnumpy()
    tyc_mapped = np.unique(Z.tyc_key(tm["tyc1"], tm["tyc2"], tm["tyc3"]).astype(np.int64))
    hip_mapped = np.unique(con.execute("SELECT hip FROM hip_map").fetchnumpy()["hip"].astype(np.int64))
    out = {k: [] for k in ("kind", "key", "ra", "dec", "pmra", "pmdec", "mag", "src")}

    def put(kind, key, ra0, de0, pmra, pmde, ep, mag, src):
        ra, de = propagate(ra0, de0, np.nan_to_num(pmra), np.nan_to_num(pmde), GAIA_EPOCH - ep)
        out["kind"].append(np.full(len(key), kind))
        out["key"].append(np.asarray(key, np.int64))
        for k, v in (("ra", ra), ("dec", de), ("pmra", pmra), ("pmdec", pmde), ("mag", mag)):
            out[k].append(np.asarray(v, np.float64))
        out["src"].append(np.broadcast_to(np.asarray(src), (len(key),)).astype(str))

    # TYC(Tycho-2 本体・TDSC): 平均位置(J2000)があればそれを、無ければ観測位置(元期 1990 + ep)。固有運動の無い星は換算しない
    d = con.execute("SELECT * FROM merge").fetchnumpy()
    d = {k: np.ma.filled(np.ma.asarray(v).astype(np.float64), np.nan) for k, v in d.items()}
    key = Z.tyc_key(d["tyc1"].astype(np.int64), d["tyc2"].astype(np.int64), d["tyc3"].astype(np.int64)).astype(np.int64)
    sel = ~np.isin(key, tyc_mapped)
    has_mean = ~np.isnan(d["ra_mdeg"])
    put("tyc", key[sel], np.where(has_mean, d["ra_mdeg"], d["ra"])[sel], np.where(has_mean, d["de_mdeg"], d["dec"])[sel],
        d["pm_ra"][sel], d["pm_de"][sel], np.where(has_mean, 2000.0, 1990.0 + np.nan_to_num(d["ep_ra1990"], nan=1.25))[sel],
        d["vt"][sel], "tycho2")
    n_t2 = int(sel.sum())
    # TYC(補遺・Tycho-1): 元期 1991.25
    key = Z.tyc_key(ext["tyc1"], ext["tyc2"], ext["tyc3"]).astype(np.int64)
    sel = ~np.isin(key, tyc_mapped)
    put("tyc", key[sel], ext["ra"][sel], ext["dec"][sel], ext["pmra"][sel], ext["pmdec"][sel], catalogs.EPOCH,
        ext["vt"][sel], ext["src"][sel])
    n_ext = int(sel.sum())
    # TYC(SIMBAD にだけある名前): SIMBAD の座標(元期 2000 とみなし、固有運動なし)
    sel = ~np.isin(sx_key, tyc_mapped)
    put("tyc", sx_key[sel], sx["ra"][sel], sx["dec"][sel], np.full(int(sel.sum()), np.nan), np.full(int(sel.sum()), np.nan),
        2000.0, np.full(int(sel.sum()), np.nan), "simbad")
    n_ext += int(sel.sum())
    # HIP: Hipparcos の 2007 年版、無ければ 1997 年版(位置の解の無い星は固有運動なし)
    h2, h1 = catalogs.hip2(), catalogs.hip_main()
    sel = ~np.isin(h2["hip"], hip_mapped)
    put("hip", h2["hip"][sel], h2["ra"][sel], h2["dec"][sel], h2["pmra"][sel], h2["pmdec"][sel], catalogs.EPOCH,
        h2["hp"][sel], "hip2")
    n_h2 = int(sel.sum())
    sel = ~np.isin(h1["hip"], hip_mapped) & ~np.isin(h1["hip"], h2["hip"])
    put("hip", h1["hip"][sel], h1["ra"][sel], h1["dec"][sel], h1["pmra"][sel], h1["pmdec"][sel], catalogs.EPOCH,
        h1["hp"][sel], "hip1")
    n_h1 = int(sel.sum())
    tab = pa.table({k: np.concatenate(v) for k, v in out.items()})
    pq.write_table(tab, WORK / "hiptyc_fallback.parquet")
    print(f"元の星表の位置で入れる: TYC {n_t2 + n_ext:,}(Tycho-2/TDSC {n_t2:,}・補遺と Tycho-1 と SIMBAD {n_ext:,})、"
          f"HIP {n_h2 + n_h1:,}(2007 年版 {n_h2:,}・1997 年版 {n_h1:,})")
    print("星表番号の数: TYC {:,}、HIP {:,}".format(len(np.union1d(tyc_mapped, np.concatenate(out["key"][:3]))),
                                               len(np.union1d(hip_mapped, h1["hip"]))))
    print(f"終わり {time.time() - t0:.0f} 秒")


if __name__ == "__main__":
    main()
