"""ステップ 2b: XZ・ZC・SAO の星表番号を、Gaia の星か、ステップ 2 で対応付けた HIP・TYC の星に対応付ける。
月の掩蔽の予報に出る星表番号。ステップ 2 の後に実行する。
XZ(VizieR の XZ80Q(I/291、Herald 2003)。位置は J2000)は次の順に探す(出力の via 列):
  near = XZ の位置から XZ_NEAR 以内で G - XZ の等級 が XZ_NEAR_GV の範囲のいちばん近い G < 17 の星(DR4 の星を先に、無ければ
         DR3 だけにある星)。二重星で、近いが暗い方の星を選ばないように、G が XZ の等級より 0.5 等を超えて暗い星はここでは選ばない
  nea1 = XZ の位置から XZ_NEA1 以内で |G - XZ の等級| ≤ XZ_NEA1_DMAG のいちばん近い星(DR4 → DR3)
  hip・tyc = XZ80Q に載っている、その XZ の星の HIP・TYC の番号の星(ステップ 2 の対応付け)。
         その星の位置が XZ の位置から XZ_ID_ARCSEC 以内のときだけ
  nea2 = XZ の位置から XZ_NEAR2 以内で |G - XZ の等級| ≤ XZ_NEAR2_DMAG のいちばん近い星(DR4 → DR3)。
         near・nea1・nea2 の半径と等級の範囲は、Occult が配っている XZ80Q(位置の多くを Gaia で更新した版)の星と比べて決めた
         (docs/gaia-dr4-local.md の 6)
  pos2 = XZ_WIDE 以内で |G - 等級| ≤ XZ_WIDE_DMAG の候補が 1 つだけのとき、その星(DR4 → DR3)
  sao  = それでも無い XZ の星のうち SAO 番号のある星は、その SAO の星(下の hd・pos で選んだ星。位置が XZ_ID_ARCSEC 以内のとき)
  own  = XZ の位置を固有運動で J2017.5 に換算したもの(位置の出典 "xz80q")
XZ80Q で位置の欄が空のレコード(386 個)は:
  dup  = 重複として削除された番号(I/291 のフラグ X、52 個)は、重複先の XZ 番号の星
  黄道から 7° より離れているので削除された星(フラグ L、168 個)は、XZ80P(Soma 1999)の位置で上と同じ順に探す(own の位置の
         出典は "xz80p")。XZ80P は XZ80N(I/201、1995 年版)の位置を HIP・ACT・PPM で置き換え、SAO などの番号を元の星表と
         照合し直した版で、168 個が全部あり(XZ80N は 152 個)、SAO の番号も多い
  none = 空のレコード(フラグ E、166 個)。番号はあるが位置のデータがどこにも無い(一度もデータが入らなかった番号 32226〜32300、
         偽のレコード・実在しないので削除された星、J 星表だけから足して後で外した星。I/291 の doc.txt の 5〜7 節)
ZC は XZ のレコードの ZC の欄から、その XZ の星を指す(3,239 個)。
XZ80Q に無い ZC 番号は、XZ80N の ZC の欄にあればその XZ の星(xzn。ZC 130・138・1601)。残りは ZC の原本(Robertson 1940 を Schlyter が
電子化した zc.zip。XZ は黄道から 7° までの星なので、その外の ZC の星)の位置(元期 1950)で確かめながら、次の順に探す:
  xzp = XZ80P の ZC の欄にあり、その XZ の星が Gaia の星のとき、その XZ の星(XZ80P の位置を 1950 に換算して原本の位置から
        ZC_ID_ARCSEC 以内のとき)
  sao = zc.zip の SAO 番号の星(上の SAO の対応付けで Gaia の星になっていて、原本の位置から ZC_ID_ARCSEC 以内のとき)。
        zc.zip の SAO の欄は 3 組の番号で中身が入れ替わっているので、位置で確かめないと使えない
  pos = 原本の位置から ZC_R 以内の G < ZC_GMAX の星を、SAO と同じスコアで選ぶ(DR4 → DR3)
  own = 原本の位置(固有運動 0)を J2017.5 の位置とする(位置の出典 "zc")
SAO(I/131A。位置は J2000(FK5))は次の順に:
  xz  = XZ80Q のレコードの SAO の欄にある SAO 番号(26,619 個)は、その XZ の星(XZ の星が own でないとき)。
        月の掩蔽の予報は XZ の星で計算されるので、SAO 番号もその XZ の星にそろえる
  hd  = SAO の HD 番号が Hipparcos(1997 年版)の HD 番号と 1 対 1 に対応するときは、その HIP の星
        (その星の位置が SAO の位置から SAO_ID_ARCSEC 以内のときだけ)
  pos = SAO の位置から SAO_R 以内の G < SAO_GMAX の星を、スコア(角距離 SAO_SCORE_R、等級の差 SAO_SCORE_M)で選ぶ(DR4 → DR3)。
        G - SAO の等級(V、無ければ写真等級 - 0.5)が SAO_DMIN〜SAO_DMAX の星だけ(とても赤い星は G が V より 2〜3 等明るい)。
        半径・等級の幅・スケールは SIMBAD の同定(SAO → Gaia DR3)との一致がいちばん多くなる値にした
  own = SAO の位置を固有運動で J2017.5 に換算したもの(位置の出典 "sao")
  削除された SAO の星(delFlag = D、53 個)は B1950(FK4)の位置を FK5 の J2000 に変換して、同じ順に探す
出力(work\\): xzsao_map.parquet(kind, key, via, target, source_id, src, ref, sep_mas, ra, dec, pmra, pmdec, mag)。
target: "gaia" = source_id(src は "dr4" か "dr3")、"hip"・"tyc"・"xz" = その星表番号(ref。TYC は zgaia.tyc_key)の星と同じ、
"own" = ra・dec・pmra・pmdec(J2017.5)・mag の星(src は "xz80q"・"xz80p"・"sao"・"zc")、"none" = 位置のデータが無い番号。
sep_mas は元の星表の位置(J2000)との角距離"""
import time
import warnings

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
from scipy.spatial import cKDTree

import catalogs
import zgaia as Z
from astro import chord, chord_to_arcsec, propagate, unit
from common import GAIA_EPOCH, N_ZONE, WORK, ZONE_DEG, duck, posix
from stage2_hiptyc import near_zones

XZ_NEAR = 0.8          # [″] near の半径
XZ_NEAR_GV = (-2.0, 0.5)   # near の G - 等級 の範囲(とても赤い星は G が V より 2 等ほど明るい。二重星の暗い方の星は G が V より暗い)
XZ_NEA1 = 0.5          # [″] nea1 の半径
XZ_NEA1_DMAG = 2.0     # nea1 の |G - 等級| の上限
XZ_ID_ARCSEC = 3.0     # hip・tyc: 対応付けた星の位置と XZ の位置の差の上限
XZ_NEAR2 = 1.0         # nea2 の半径(XZ80Q の位置は、Hipparcos・Tycho の時代の位置で、J2000 で Gaia の星と 1% が 0.38″ 以上離れている)
XZ_NEAR2_DMAG = 1.0    # nea2 の |G - 等級| の上限
XZ_WIDE = 2.0          # pos2 の半径
XZ_WIDE_DMAG = 1.5
SAO_ID_ARCSEC = 10.0   # hd: HIP の星の位置と SAO の位置の差の上限
SAO_R = 30.0           # pos の半径(SAO の J2000 の位置は Gaia と中央値で 1.2″、1% は 6″ 以上ずれている)
SAO_GMAX = 14.0        # pos の相手(SAO の星はほとんど V < 11)
SAO_SCORE_R = 1.5      # スコアのスケール: 角距離 [″]
SAO_SCORE_M = 0.5      # 同じく等級の差 [等]
SAO_DMIN = -3.0        # G - SAO の等級 の範囲
SAO_DMAX = 2.0
ZC_ID_ARCSEC = 3.0     # ZC の xzp・sao: その星の位置と ZC の原本の位置(元期 1950)の差の上限
ZC_R = 5.0             # ZC の pos の半径(原本の位置は、XZ 経由で対応付いた ZC の星と 99% が 1.5″ 以内)
ZC_GMAX = 12.0         # ZC の pos の相手(ZC の星は 10 等より明るい)

warnings.filterwarnings("ignore", message="Arrow output on a DB-API result")


def zones(dec):
    return np.clip(np.floor((np.asarray(dec) + 90) / ZONE_DEG).astype(np.int64) + 1, 1, N_ZONE)


def cands(sub, z, epoch, gmax=None):
    """ゾーン z とその両隣の G < 17 の星を、元期 epoch に換算したもの: (source_id, ra, dec, g)。無ければ None。"""
    c = near_zones(sub, int(z))
    if c is None:
        return None
    sid, ra, de, g, pmra, pmde = c
    if gmax is not None:
        m = g < gmax
        sid, ra, de, g, pmra, pmde = sid[m], ra[m], de[m], g[m], pmra[m], pmde[m]
        if not len(sid):
            return None
    ra, de = propagate(ra, de, pmra, pmde, epoch - GAIA_EPOCH)
    return sid, ra, de, g


def neighbours(c, ra, de, radius, k=12):
    """候補 c のうち (ra, de) から radius 以内の星: 番号 [n, k](無ければ -1)と角距離 [″](無ければ inf)。"""
    sid = c[0]
    d, idx = cKDTree(unit(c[1], c[2])).query(unit(ra, de), k=k, distance_upper_bound=chord(radius))
    f = idx < len(sid)
    return np.where(f, idx, -1), np.where(f, chord_to_arcsec(d), np.inf)


def gaia_positions(con, sids, srcs, epoch):
    """(source_id, src) → 元期 epoch の位置。G < 17 の星(ステップ 1・1b)に無ければ NaN。"""
    ra = np.full(len(sids), np.nan)
    de = np.full(len(sids), np.nan)
    for src, sub in (("dr4", "g17"), ("dr3", "g17_dr3")):
        m = (srcs == src) & (sids >= 0)
        if not m.any():
            continue
        con.register("need", pa.table({"source_id": np.unique(sids[m])}))
        t = con.execute(f"""SELECT source_id, ra, dec, pmra, pmdec FROM read_parquet('{posix(WORK / sub)}/**/*.parquet',
                            hive_partitioning = false) SEMI JOIN need USING (source_id)""").fetchnumpy()
        o = np.argsort(t["source_id"])
        ss = t["source_id"][o]
        j = np.minimum(np.searchsorted(ss, sids[m]), len(ss) - 1)
        ok = ss[j] == sids[m]
        a, d = propagate(t["ra"][o][j], t["dec"][o][j], np.nan_to_num(t["pmra"][o][j]), np.nan_to_num(t["pmdec"][o][j]),
                         epoch - GAIA_EPOCH)
        idx = np.nonzero(m)[0]
        ra[idx[ok]], de[idx[ok]] = a[ok], d[ok]
    return ra, de


class Targets:
    """星表番号ごとの行き先を集める。"""

    def __init__(self, kind, keys):
        n = len(keys)
        self.kind = kind
        self.key = np.asarray(keys, np.int64)
        self.via = np.full(n, "", dtype="<U4")
        self.target = np.full(n, "", dtype="<U4")
        self.sid = np.full(n, -1, np.int64)
        self.src = np.full(n, "", dtype="<U5")
        self.ref = np.full(n, -1, np.int64)
        self.sep = np.full(n, np.nan)
        self.pos = np.full((n, 5), np.nan)

    def todo(self):
        return self.target == ""

    def set_gaia(self, idx, via, sid, src, sep):
        self.via[idx], self.target[idx], self.sid[idx], self.src[idx], self.sep[idx] = via, "gaia", sid, src, sep

    def set_ref(self, idx, via, target, ref, sep=np.nan):
        self.via[idx], self.target[idx], self.ref[idx], self.sep[idx] = via, target, ref, sep

    def set_none(self, idx):
        self.via[idx], self.target[idx] = "none", "none"

    def set_own(self, idx, src, ra, de, pmra, pmde, mag, epoch):
        a, d = propagate(ra, de, pmra, pmde, GAIA_EPOCH - epoch)
        self.via[idx], self.target[idx], self.src[idx] = "own", "own", src
        self.pos[idx] = np.column_stack([a, d, pmra, pmde, mag])

    def table(self):
        return pa.table({"kind": np.full(len(self.key), self.kind), "key": self.key, "via": self.via, "target": self.target,
                         "source_id": self.sid, "src": self.src, "ref": self.ref, "sep_mas": self.sep * 1000,
                         "ra": self.pos[:, 0], "dec": self.pos[:, 1], "pmra": self.pos[:, 2], "pmdec": self.pos[:, 3],
                         "mag": self.pos[:, 4]})

    def counts(self):
        v, c = np.unique(self.via, return_counts=True)
        return "、".join(f"{a} {b:,}" for a, b in zip(v, c))


def hiptyc_targets():
    """ステップ 2 の対応付け: HIP → (source_id, src)、TYC のキー → (source_id, src)、Gaia に無い HIP・TYC → 位置(J2017.5)。"""
    hip = pq.read_table(WORK / "hip_map.parquet").to_pydict()
    tyc = pq.read_table(WORK / "tyc_map.parquet").to_pydict()
    fb = pq.read_table(WORK / "hiptyc_fallback.parquet").to_pydict()
    H = {h: (s, r) for h, s, r in zip(hip["hip"], hip["source_id"], hip["src"])}
    tk = Z.tyc_key(tyc["tyc1"], tyc["tyc2"], tyc["tyc3"]).astype(np.int64)
    T = {int(k): (s, r) for k, s, r in zip(tk, tyc["source_id"], tyc["src"])}
    F = {(k, int(n)): (a, d, pa_, pd_) for k, n, a, d, pa_, pd_ in zip(fb["kind"], fb["key"], fb["ra"], fb["dec"],
                                                                       fb["pmra"], fb["pmdec"])}
    return H, T, F


def ref_positions(con, kinds, refs, H, T, F, epoch):
    """("hip" か "tyc", 番号) の星の、元期 epoch の位置と、Gaia の星なら (source_id, src)。"""
    n = len(refs)
    sid = np.full(n, -1, np.int64)
    src = np.full(n, "", dtype="<U3")
    fra = np.full(n, np.nan)
    fde = np.full(n, np.nan)
    for i, (k, r) in enumerate(zip(kinds, refs)):
        g = (H if k == "hip" else T).get(int(r))
        if g is not None:
            sid[i], src[i] = g
            continue
        f = F.get((k, int(r)))
        if f is not None:
            fra[i], fde[i] = propagate(f[0], f[1], f[2], f[3], epoch - GAIA_EPOCH)
    ra, de = gaia_positions(con, sid, src, epoch)
    ra = np.where(np.isnan(ra), fra, ra)
    de = np.where(np.isnan(de), fde, de)
    return sid, src, ra, de


def xz_near(R, X, zone, radius, lo, hi, via):
    """まだ行き先の無い XZ の星を、XZ の位置から radius 以内で lo ≤ G - XZ の等級 ≤ hi のいちばん近い G < 17 の星に(DR4 → DR3)。
    XZ の等級が無い星は等級で絞らない。"""
    todo_all = np.nonzero(R.todo())[0]
    for z in np.unique(zone[todo_all]):
        todo = todo_all[zone[todo_all] == z]
        for sub, s in (("g17", "dr4"), ("g17_dr3", "dr3")):
            c = cands(sub, z, catalogs.XZ_EPOCH)
            if c is None or not len(todo):
                continue
            j, sp = neighbours(c, X["ra"][todo], X["dec"][todo], radius)
            dm = np.where(j >= 0, c[3][np.maximum(j, 0)], np.nan) - X["mag"][todo][:, None]
            ok = (j >= 0) & ~((dm < lo) | (dm > hi))
            sp = np.where(ok, sp, np.inf)
            b = sp.argmin(axis=1)
            r = np.arange(len(todo))
            h = np.isfinite(sp[r, b])
            R.set_gaia(todo[h], via, c[0][j[r, b][h]], s, sp[r, b][h])
            todo = todo[~h]


def xz_ids(con, R, X, I, H, T, F):
    """まだ行き先の無い XZ の星を、XZ80Q に載っているその星の HIP・TYC の番号の星に(位置が XZ_ID_ARCSEC 以内のとき)。"""
    ix = {int(x): i for i, x in enumerate(I["xz"])}
    kinds, refs, rows = [], [], []
    for i in np.nonzero(R.todo())[0]:
        j = ix.get(int(R.key[i]))
        if j is None:
            continue
        if I["hip"][j] > 0:
            kinds.append("hip"), refs.append(int(I["hip"][j])), rows.append(i)
        elif I["tyc1"][j] > 0:
            kinds.append("tyc"), refs.append(int(Z.tyc_key(I["tyc1"][j], I["tyc2"][j], I["tyc3"][j]))), rows.append(i)
    rows = np.array(rows, np.int64)
    if not len(rows):
        return
    sid, src, ra, de = ref_positions(con, kinds, refs, H, T, F, catalogs.XZ_EPOCH)
    sp = np.where(np.isfinite(ra), chord_to_arcsec(np.linalg.norm(
        unit(np.nan_to_num(ra), np.nan_to_num(de)) - unit(X["ra"][rows], X["dec"][rows]), axis=1)), np.inf)
    ok = sp <= XZ_ID_ARCSEC
    kinds = np.array(kinds)
    refs = np.array(refs, np.int64)
    g = ok & (sid >= 0)
    R.set_gaia(rows[g], kinds[g], sid[g], src[g], sp[g])
    o = ok & (sid < 0)
    for k in ("hip", "tyc"):
        m = o & (kinds == k)
        R.set_ref(rows[m], k, k, refs[m], sp[m])
    print(f"XZ hip・tyc: 番号のある星 {len(rows):,}、位置が {XZ_ID_ARCSEC}″ 以内 {int(ok.sum()):,}"
          f"(うち Gaia でない星 {int(o.sum()):,})", flush=True)


def match_xz(con, X, I, H, T, F, own_src="xz80q"):
    t0 = time.time()
    R = Targets("xz", X["xz"])
    zone = zones(X["dec"])
    xz_near(R, X, zone, XZ_NEAR, *XZ_NEAR_GV, via="near")
    xz_near(R, X, zone, XZ_NEA1, -XZ_NEA1_DMAG, XZ_NEA1_DMAG, via="nea1")
    print(f"XZ near・nea1: {int(np.isin(R.via, ['near', 'nea1']).sum()):,} / {len(R.key):,}({time.time() - t0:.0f} 秒)", flush=True)
    xz_ids(con, R, X, I, H, T, F)
    xz_near(R, X, zone, XZ_NEAR2, -XZ_NEAR2_DMAG, XZ_NEAR2_DMAG, via="nea2")
    # ---- pos2
    todo_all = np.nonzero(R.todo())[0]
    for z in np.unique(zone[todo_all]):
        todo = todo_all[zone[todo_all] == z]
        for sub, s in (("g17", "dr4"), ("g17_dr3", "dr3")):
            c = cands(sub, z, catalogs.XZ_EPOCH)
            if c is None or not len(todo):
                continue
            j, sp = neighbours(c, X["ra"][todo], X["dec"][todo], XZ_WIDE)
            dm = np.where(j >= 0, c[3][np.maximum(j, 0)], np.nan) - X["mag"][todo][:, None]
            ok = (j >= 0) & (np.abs(dm) <= XZ_WIDE_DMAG)
            nok = ok.sum(axis=1)
            b = ok.argmax(axis=1)
            r = np.arange(len(todo))
            one = nok == 1
            R.set_gaia(todo[one], "pos2", c[0][j[r, b][one]], s, sp[r, b][one])
            todo = todo[nok == 0]
    # ---- own
    o = np.nonzero(R.todo())[0]
    R.set_own(o, own_src, X["ra"][o], X["dec"][o], X["pmra"][o], X["pmdec"][o], X["mag"][o], catalogs.XZ_EPOCH)
    print(f"XZ({own_src}): {R.counts()}({time.time() - t0:.0f} 秒)", flush=True)
    return R


def xz_from_sao(con, rx, rs, X):
    """own の XZ の星のうち SAO 番号のある星を、その SAO の星(hd・pos で選んだ星)に。位置が XZ_ID_ARCSEC 以内のときだけ。"""
    si = {int(k): i for i, k in enumerate(rs.key)}
    rows, cand = [], []
    for i in np.nonzero(rx.target == "own")[0]:
        s = int(X["sao"][i])
        j = si.get(s) if s > 0 else None
        if j is not None and rs.via[j] in ("hd", "pos") and rs.target[j] in ("gaia", "hip"):
            rows.append(i), cand.append(j)
    rows, cand = np.array(rows, np.int64), np.array(cand, np.int64)
    if not len(rows):
        return
    g = rs.target[cand] == "gaia"
    ra, de = gaia_positions(con, np.where(g, rs.sid[cand], -1), rs.src[cand], catalogs.XZ_EPOCH)
    sp = np.where(np.isfinite(ra), chord_to_arcsec(np.linalg.norm(
        unit(np.nan_to_num(ra), np.nan_to_num(de)) - unit(X["ra"][rows], X["dec"][rows]), axis=1)), np.inf)
    ok = g & (sp <= XZ_ID_ARCSEC)
    rx.set_gaia(rows[ok], "sao", rs.sid[cand[ok]], rs.src[cand[ok]], sp[ok])
    rx.pos[rows[ok]] = np.nan
    print(f"XZ sao: own の XZ のうち SAO の星を使える {len(rows):,}、位置が {XZ_ID_ARCSEC}″ 以内 {int(ok.sum()):,}。XZ: {rx.counts()}",
          flush=True)


def match_sao(con, S, X, Hm, H, T, F, rx):
    t0 = time.time()
    R = Targets("sao", S["sao"])
    n = len(R.key)
    mag = np.where(np.isfinite(S["vmag"]), S["vmag"], S["pmag"] - 0.5)
    # ---- xz(XZ の星が own でないとき)
    xz_own = set(rx.key[rx.target == "own"].tolist())
    xz_of = {int(s): int(x) for s, x in zip(X["sao"], X["xz"]) if s > 0 and int(x) not in xz_own}
    rows = np.array([i for i, s in enumerate(R.key) if int(s) in xz_of], np.int64)
    R.set_ref(rows, "xz", "xz", np.array([xz_of[int(R.key[i])] for i in rows], np.int64))
    print(f"SAO xz: {len(rows):,} / {n:,}", flush=True)
    # ---- hd(1 対 1 のときだけ)
    hd_s, cnt_s = np.unique(S["hd"][S["hd"] > 0], return_counts=True)
    hd_h, cnt_h = np.unique(Hm["hd"][Hm["hd"] > 0], return_counts=True)
    one_s = set(hd_s[cnt_s == 1].tolist())
    hip_of = {int(d): int(h) for d, h in zip(Hm["hd"], Hm["hip"]) if d > 0}
    one_h = set(hd_h[cnt_h == 1].tolist())
    todo = np.nonzero(R.todo())[0]
    rows = np.array([i for i in todo if S["hd"][i] in one_s and S["hd"][i] in one_h], np.int64)
    if len(rows):
        refs = np.array([hip_of[int(S["hd"][i])] for i in rows], np.int64)
        sid, src, ra, de = ref_positions(con, ["hip"] * len(rows), refs, H, T, F, catalogs.SAO_EPOCH)
        sp = np.where(np.isfinite(ra), chord_to_arcsec(np.linalg.norm(
            unit(np.nan_to_num(ra), np.nan_to_num(de)) - unit(S["ra"][rows], S["dec"][rows]), axis=1)), np.inf)
        ok = sp <= SAO_ID_ARCSEC
        g = ok & (sid >= 0)
        R.set_gaia(rows[g], "hd", sid[g], src[g], sp[g])
        o = ok & (sid < 0)
        R.set_ref(rows[o], "hd", "hip", refs[o], sp[o])
        print(f"SAO hd: 1 対 1 の HD {len(rows):,}、位置が {SAO_ID_ARCSEC}″ 以内 {int(ok.sum()):,}", flush=True)
    # ---- pos
    todo_all = np.nonzero(R.todo())[0]
    zone = zones(S["dec"])
    for z in np.unique(zone[todo_all]):
        todo = todo_all[zone[todo_all] == z]
        for sub, s in (("g17", "dr4"), ("g17_dr3", "dr3")):
            c = cands(sub, z, catalogs.SAO_EPOCH, SAO_GMAX)
            if c is None or not len(todo):
                continue
            j, sp = neighbours(c, S["ra"][todo], S["dec"][todo], SAO_R, k=16)
            dm = np.where(j >= 0, c[3][np.maximum(j, 0)], np.nan) - mag[todo][:, None]
            ok = (j >= 0) & ~(dm < SAO_DMIN) & ~(dm > SAO_DMAX)
            sc = np.where(ok, (sp / SAO_SCORE_R) ** 2 + np.nan_to_num(dm / SAO_SCORE_M) ** 2, np.inf)
            b = sc.argmin(axis=1)
            r = np.arange(len(todo))
            h = np.isfinite(sc[r, b])
            R.set_gaia(todo[h], "pos", c[0][j[r, b][h]], s, sp[r, b][h])
            todo = todo[~h]
    # ---- own
    o = np.nonzero(R.todo())[0]
    R.set_own(o, "sao", S["ra"][o], S["dec"][o], S["pmra"][o], S["pmdec"][o], mag[o], catalogs.SAO_EPOCH)
    print(f"SAO: {R.counts()}({time.time() - t0:.0f} 秒)", flush=True)
    return R


def gaia_of_sao(rs, j, rx, xi, H):
    """SAO の対応付けの j 行目の星の (source_id, src)。Gaia の星でなければ None。"""
    t = rs.target[j]
    if t == "gaia":
        return int(rs.sid[j]), str(rs.src[j])
    if t == "xz":
        i = xi.get(int(rs.ref[j]))
        if i is not None and rx.target[i] == "gaia":
            return int(rx.sid[i]), str(rx.src[i])
    if t == "hip":
        g = H.get(int(rs.ref[j]))
        if g is not None and g[0] >= 0:
            return int(g[0]), str(g[1])
    return None


def match_zc(con, Q, keys, P, xz_gaia, rs, rx, H):
    """XZ80Q・XZ80N に無い ZC 番号 keys を、ZC の原本の位置(元期 ZC_EPOCH)で確かめながら対応付ける。"""
    t0 = time.time()
    R = Targets("zc", keys)
    q = {int(k): i for i, k in enumerate(Q["zc"])}
    qi = np.array([q[int(k)] for k in keys], np.int64)
    ra, de, mag = Q["ra"][qi], Q["dec"][qi], Q["mag"][qi]
    uq = unit(ra, de)
    # ---- xzp: XZ80P の ZC の欄
    pz = {int(z): i for i, z in enumerate(P["zc"]) if z > 0}
    rows = np.array([i for i, k in enumerate(R.key) if int(k) in pz and int(P["xz"][pz[int(k)]]) in xz_gaia], np.int64)
    if len(rows):
        pi = np.array([pz[int(R.key[i])] for i in rows], np.int64)
        a, d = propagate(P["ra"][pi], P["dec"][pi], np.nan_to_num(P["pmra"][pi]), np.nan_to_num(P["pmdec"][pi]),
                         catalogs.ZC_EPOCH - catalogs.XZ_EPOCH)
        sp = chord_to_arcsec(np.linalg.norm(unit(a, d) - uq[rows], axis=1))
        ok = sp <= ZC_ID_ARCSEC
        R.set_ref(rows[ok], "xzp", "xz", P["xz"][pi][ok], sp[ok])
        print(f"ZC xzp: XZ80P の ZC の欄にある {len(rows):,}、原本の位置から {ZC_ID_ARCSEC}″ 以内 {int(ok.sum()):,}"
              f"(ZC {R.key[rows].tolist()} → XZ {P['xz'][pi].tolist()})", flush=True)
    # ---- sao: zc.zip の SAO 番号の星
    si = {int(k): j for j, k in enumerate(rs.key)}
    xi = {int(k): i for i, k in enumerate(rx.key)}
    rows, sid, src = [], [], []
    for i in np.nonzero(R.todo())[0]:
        j = si.get(int(Q["sao"][qi[i]]))
        g = gaia_of_sao(rs, j, rx, xi, H) if j is not None else None
        if g is not None:
            rows.append(i), sid.append(g[0]), src.append(g[1])
    rows, sid, src = np.array(rows, np.int64), np.array(sid, np.int64), np.array(src, dtype="<U3")
    if len(rows):
        a, d = gaia_positions(con, sid, src, catalogs.ZC_EPOCH)
        sp = np.where(np.isfinite(a), chord_to_arcsec(np.linalg.norm(unit(np.nan_to_num(a), np.nan_to_num(d)) - uq[rows],
                                                                     axis=1)), np.inf)
        ok = sp <= ZC_ID_ARCSEC
        R.set_gaia(rows[ok], "sao", sid[ok], src[ok], sp[ok])
        print(f"ZC sao: SAO の星が Gaia の星 {len(rows):,}、原本の位置から {ZC_ID_ARCSEC}″ 以内 {int(ok.sum()):,}", flush=True)
    # ---- pos
    todo_all = np.nonzero(R.todo())[0]
    zone = zones(de)
    for z in np.unique(zone[todo_all]):
        todo = todo_all[zone[todo_all] == z]
        for sub, s in (("g17", "dr4"), ("g17_dr3", "dr3")):
            c = cands(sub, z, catalogs.ZC_EPOCH, ZC_GMAX)
            if c is None or not len(todo):
                continue
            j, sp = neighbours(c, ra[todo], de[todo], ZC_R, k=16)
            dm = np.where(j >= 0, c[3][np.maximum(j, 0)], np.nan) - mag[todo][:, None]
            ok = (j >= 0) & ~(dm < SAO_DMIN) & ~(dm > SAO_DMAX)
            sc = np.where(ok, (sp / SAO_SCORE_R) ** 2 + np.nan_to_num(dm / SAO_SCORE_M) ** 2, np.inf)
            b = sc.argmin(axis=1)
            r = np.arange(len(todo))
            h = np.isfinite(sc[r, b])
            R.set_gaia(todo[h], "pos", c[0][j[r, b][h]], s, sp[r, b][h])
            todo = todo[~h]
    # ---- own
    o = np.nonzero(R.todo())[0]
    R.set_own(o, "zc", ra[o], de[o], np.zeros(len(o)), np.zeros(len(o)), mag[o], catalogs.ZC_EPOCH)
    print(f"ZC(原本): {R.counts()}({time.time() - t0:.0f} 秒)", flush=True)
    return R


def main():
    t0 = time.time()
    con = duck()
    X = catalogs.xz80q()
    I = catalogs.xz80q_ids()
    E = catalogs.xz80q_empty()
    N = catalogs.xz80n()
    P = catalogs.xz80p()
    Q = catalogs.zc_robertson()
    S = catalogs.sao(deleted=True)
    Hm = catalogs.hip_main()
    H, T, F = hiptyc_targets()
    print(f"XZ {len(X['xz']):,}(位置の無いレコード {len(E['xz']):,})、I/291 {len(I['xz']):,}、XZ80N {len(N['xz']):,}、"
          f"XZ80P {len(P['xz']):,}、ZC の原本 {len(Q['zc']):,}、"
          f"SAO {len(S['sao']):,}(削除された星 {int(S['deleted'].sum()):,})、Hipparcos {len(Hm['hip']):,}"
          f"({time.time() - t0:.0f} 秒)", flush=True)
    allxz = np.union1d(X["xz"], E["xz"])
    assert len(allxz) == len(X["xz"]) + len(E["xz"]) and allxz[0] == 1 and allxz[-1] == len(allxz), "XZ の番号に抜けがある"
    rx = match_xz(con, X, I, H, T, F)
    # 黄道から離れているので削除された XZ の星は XZ80P の位置で
    lk = E["xz"][E["kind"] == "L"]
    XP = {k: v[np.isin(P["xz"], lk)] for k, v in P.items()}
    assert np.array_equal(np.sort(XP["xz"]), lk), "XZ80P に無い、黄道から離れているので削除された XZ の星がある"
    rp = match_xz(con, XP, I, H, T, F, own_src="xz80p")
    rs = match_sao(con, S, X, Hm, H, T, F, rx)
    xz_from_sao(con, rx, rs, X)
    xz_from_sao(con, rp, rs, XP)
    # 重複として削除された XZ 番号 → 重複先の XZ、位置のデータの無い XZ 番号 → none
    em = ~np.isin(E["xz"], XP["xz"])
    re_ = Targets("xz", E["xz"][em])
    dup = E["kind"][em] == "X"
    re_.set_ref(np.nonzero(dup)[0], "dup", "xz", E["alt"][em][dup])
    re_.set_none(np.nonzero(~dup)[0])
    print(f"XZ(位置の無いレコード): 重複先の番号 {int(dup.sum()):,}、XZ80P の位置 {len(XP['xz']):,}、"
          f"位置のデータが無い {int((~dup).sum()):,}", flush=True)
    # ZC → XZ
    zc = X["zc"] > 0
    rz = Targets("zc", X["zc"][zc])
    rz.set_ref(np.arange(int(zc.sum())), "xz", "xz", X["xz"][zc])
    # 同じ ZC 番号の XZ が XZ80Q と XZ80N で同じか
    occ = dict(zip(X["zc"][zc].tolist(), X["xz"][zc].tolist()))
    nz = N["zc"] > 0
    diff = [(int(z), int(x), occ[int(z)]) for z, x in zip(N["zc"][nz], N["xz"][nz]) if int(z) in occ and occ[int(z)] != int(x)]
    if diff:
        print(f"ZC: XZ80N と XZ80Q で XZ の番号が違う {len(diff):,}(XZ80Q を使う。例 {diff[:5]})", flush=True)
    ext = [(int(z), int(x)) for z, x in zip(N["zc"][nz], N["xz"][nz]) if int(z) not in occ]
    rz2 = Targets("zc", [z for z, _ in ext])
    rz2.set_ref(np.arange(len(ext)), "xzn", "xz", np.array([x for _, x in ext], np.int64))
    have_zc = np.union1d(X["zc"][zc], rz2.key)
    assert have_zc.max() <= catalogs.ZC_N
    rest = np.setdiff1d(np.arange(1, catalogs.ZC_N + 1), have_zc)
    xz_gaia = set(np.concatenate([t.key[t.target == "gaia"] for t in (rx, rp)]).tolist())
    rz3 = match_zc(con, Q, rest, P, xz_gaia, rs, rx, H)
    print(f"ZC: XZ80Q から {len(rz.key):,}、XZ80N から {len(rz2.key):,}(ZC {[z for z, _ in ext]})、"
          f"ZC の原本の位置で {len(rest):,}", flush=True)
    pq.write_table(pa.concat_tables([t.table() for t in (rx, rp, re_, rz, rz2, rz3, rs)]), WORK / "xzsao_map.parquet")
    print(f"書いた: {WORK / 'xzsao_map.parquet'}({time.time() - t0:.0f} 秒)")


if __name__ == "__main__":
    main()
