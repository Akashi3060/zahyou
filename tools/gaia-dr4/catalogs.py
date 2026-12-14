"""元の星表(CDS の固定長のテキストなど)を読む。Hipparcos・Tycho の位置は元期 J1991.25(ICRS)。
- Hipparcos(2007 年版、I/311 hip2.dat.gz)
- Hipparcos(1997 年版、I/239 hip_main.dat)と、その二重星・多重星の成分ごとの解(I/239 h_dm_com.dat.gz)
- Tycho-2 の補遺 1・2(I/259 suppl_1.dat.gz・suppl_2.dat.gz。Tycho-2 本体に無い Hipparcos・Tycho-1 の星)
- Tycho-1(I/239 tyc_main.dat)
- XZ80Q: Occult の XZ.zip の xz80.dat(位置は J2000。Occult が今使っているもの)と、VizieR の I/291 xz80q.dat
  (2003 年版。XZ の星ごとの HIP・TYC の番号と、星の無い番号(削除・空のレコード)を使う)
- XZ80N(I/201 j2000.dat.gz。1995 年版。XZ80Q で黄道からの距離で削除された星の ZC 番号を使う)
- XZ80P(Soma 1999、xz80p.zip。XZ80Q で黄道からの距離で削除された星の位置と SAO 番号、ZC 番号を使う)
- ZC(Robertson 1940 を Schlyter が電子化した zc.zip。XZ に無い ZC の星の位置(B1950)と SAO 番号を使う)
- SAO(I/131A sao.dat.gz。位置は J2000(FK5)。削除された星は B1950(FK4)の位置だけなので、FK5 の J2000 に変換する)
Tycho-2 本体は Gaia のアーカイブの tycho2tdsc_merge を使う(stage2_hiptyc.py)。"""
import gzip
import math
import zipfile

import numpy as np

from astro import fk4_to_fk5
from common import RAW

EPOCH = 1991.25


def _f(s):
    s = s.strip()
    return float(s) if s else math.nan


def _i(s):
    s = s.strip()
    return int(s) if s else -1


def _cols(rows, names):
    return {k: np.array([r[i] for r in rows]) for i, k in enumerate(names)}


def hip2():
    """Hipparcos(2007 年版): hip, ra, dec [度], pmra, pmdec [mas/年], hp。"""
    rows = []
    with gzip.open(RAW / "hipparcos" / "hip2.dat.gz", "rt", encoding="latin-1") as f:
        for line in f:
            rows.append((int(line[0:6]), math.degrees(float(line[15:28])), math.degrees(float(line[29:42])),
                         _f(line[51:59]), _f(line[60:68]), _f(line[129:136])))
    return _cols(rows, ["hip", "ra", "dec", "pmra", "pmdec", "hp"])


def _hms(s):
    h, m, sec = s.split()
    return (int(h) + int(m) / 60 + float(sec) / 3600) * 15


def _dms(s):
    s = s.strip()
    sign = -1 if s.startswith("-") else 1
    d, m, sec = s.lstrip("+-").split()
    return sign * (int(d) + int(m) / 60 + float(sec) / 3600)


def hip_main():
    """Hipparcos(1997 年版): hip, ra, dec, pmra, pmdec, hp, hd, astroref。位置の解の無い星は時分秒の欄(固有運動なし)。
    astroref は位置がどれを指すか(H10): 成分の文字(A〜Z)、* = 二重星・多重星の光中心、+ = 重心、空白 = 単独の星。"""
    rows = []
    with open(RAW / "hipparcos" / "hip_main.dat", encoding="latin-1") as f:
        for line in f:
            ra, de = _f(line[51:63]), _f(line[64:76])
            if math.isnan(ra):
                ra, de = _hms(line[17:28]), _dms(line[29:40])
            rows.append((int(line[8:14]), ra, de, _f(line[87:95]), _f(line[96:104]), _f(line[274:281]), _i(line[390:396]),
                         line[77]))
    return _cols(rows, ["hip", "ra", "dec", "pmra", "pmdec", "hp", "hd", "astroref"])


def hip_dm_com():
    """Hipparcos(1997 年版)の二重星・多重星の成分の解(Double and Multiple Systems Annex の C 部、h_dm_com.dat.gz)。
    1 行が 1 つの成分: ccdm, sol(同じ CCDM の解の番号), comp(成分の文字), hip, hp, ra, dec(元期 J1991.25), pmra, pmdec。
    固有運動の欄が空の成分は NaN。"""
    rows = []
    with gzip.open(RAW / "hipparcos" / "h_dm_com.dat.gz", "rt", encoding="latin-1") as f:
        for line in f:
            p = line.rstrip("\n").split("|")
            rows.append((p[0].strip(), int(p[1]), p[12].strip(), int(p[13]), _f(p[14]), _f(p[20]), _f(p[21]),
                         _f(p[23]), _f(p[24])))
    return _cols(rows, ["ccdm", "sol", "comp", "hip", "hp", "ra", "dec", "pmra", "pmdec"])


def tycho2_suppl(n):
    """Tycho-2 の補遺 n(1 か 2): tyc1, tyc2, tyc3, flag(H = Hipparcos の値、T = Tycho-1 の値), ra, dec, pmra, pmdec, bt, vt, hip。"""
    rows = []
    with gzip.open(RAW / "tycho2" / f"suppl_{n}.dat.gz", "rt", encoding="latin-1") as f:
        for line in f:
            rows.append((int(line[0:4]), int(line[5:10]), int(line[11:12]), line[13], float(line[15:27]), float(line[28:40]),
                         _f(line[41:48]), _f(line[49:56]), _f(line[83:89]), _f(line[96:102]), _i(line[115:121])))
    return _cols(rows, ["tyc1", "tyc2", "tyc3", "flag", "ra", "dec", "pmra", "pmdec", "bt", "vt", "hip"])


def tycho1():
    """Tycho-1: tyc1, tyc2, tyc3, ra, dec, pmra, pmdec, bt, vt, hip。"""
    rows = []
    with open(RAW / "tycho1" / "tyc_main.dat", encoding="latin-1") as f:
        for line in f:
            t1, t2, t3 = line[2:14].split()
            rows.append((int(t1), int(t2), int(t3), float(line[51:63]), float(line[64:76]), _f(line[87:95]), _f(line[96:104]),
                         _f(line[217:223]), _f(line[230:236]), _i(line[210:216])))
    return _cols(rows, ["tyc1", "tyc2", "tyc3", "ra", "dec", "pmra", "pmdec", "bt", "vt", "hip"])


XZ_DTYPE = np.dtype([("ra", "<i4"), ("pmra", "<f4"), ("dec", "<i4"), ("pmdec", "<f4"), ("mv", "<i2"), ("mp", "<i2"),
                     ("mr", "<i2"), ("sp", "u1"), ("dbl", "S1"), ("xz", "<i4"), ("sao", "<i4"), ("zc", "<i2"), ("var", "S1")])
XZ_EPOCH = 2000.0
SAO_EPOCH = 2000.0
ZC_EPOCH = 1950.0   # ZC の原本の位置(B1950)の元期
ZC_N = 3539   # ZC(Robertson 1940)の星の数。番号は 1〜3539


def xz_occult():
    """Occult の XZ80Q(XZ.zip の xz80.dat、35 バイトのレコード): xz, ra, dec [度、J2000], pmra(×cosδ)・pmdec [mas/年],
    mag(V。無ければ赤色等級、写真等級の順。どれも無ければ NaN), sao, zc。位置の無いレコード(XZ 番号 0、赤緯 -90)は除く。
    レコードの形式は Occult の XZ80Q.ReadStarEntry と同じ(赤経は 1e-7 度 + 180°、固有運動は度/年で赤経方向は cosδ を掛けない)。"""
    with zipfile.ZipFile(RAW / "xz" / "XZ.zip") as z:
        x = np.frombuffer(z.read("xz80.dat"), dtype=XZ_DTYPE)
    de = x["dec"] / 1e7
    ok = (x["xz"] > 0) & (de > -89.9)
    x, de = x[ok], de[ok]
    m = np.where(x["mv"] != 0, x["mv"], np.where(x["mr"] != 0, x["mr"], x["mp"])).astype(np.float64)
    return {"xz": x["xz"].astype(np.int64), "ra": x["ra"] / 1e7 + 180.0, "dec": de,
            "pmra": x["pmra"].astype(np.float64) * 3.6e6 * np.cos(np.radians(de)),
            "pmdec": x["pmdec"].astype(np.float64) * 3.6e6,
            "mag": np.where(m != 0, m / 100.0, np.nan), "sao": x["sao"].astype(np.int64), "zc": x["zc"].astype(np.int64)}


def xz80q_ids():
    """VizieR I/291 xz80q.dat の、XZ の星ごとの HIP・TYC の番号: xz, hip(無ければ -1), tyc1, tyc2, tyc3(無ければ -1)。"""
    rows = []
    with open(RAW / "xz" / "I291" / "xz80q.dat", encoding="latin-1") as f:
        for line in f:
            line = line.rstrip("\r\n").ljust(180)   # 削除された星の行は短い
            xz = int(line[0:6])
            k = line[116]
            hip, t = -1, (-1, -1, -1)
            if k == "H" and line[117:123].strip():
                hip = int(line[117:123])
            elif k == "T":
                t = tuple(int(v) for v in line[117:129].split("-"))
            rows.append((xz, hip) + t)
    return _cols(rows, ["xz", "hip", "tyc1", "tyc2", "tyc3"])


def xz80q_empty():
    """VizieR I/291 xz80q.dat の、星の無い XZ 番号(削除・空のレコード): xz, kind, alt。kind は "L"(黄道から 7° より離れているので
    削除)、"E"(空のレコード。番号だけで星のデータが無い)、"X"(重複なので削除)。alt は X のときの重複先の XZ 番号
    (ほかは -1)。"""
    rows = []
    with open(RAW / "xz" / "I291" / "xz80q.dat", encoding="latin-1") as f:
        for line in f:
            line = line.rstrip("\r\n")
            if len(line) >= 170:
                continue
            k = line[6]
            rows.append((int(line[0:6]), k, int(line[7:17]) if k == "X" else -1))
    return _cols(rows, ["xz", "kind", "alt"])


def xz80n():
    """VizieR I/201 j2000.dat.gz(XZ80N): xz, ra, dec [度、J2000(FK5)、元期 J2000], pmra(×cosδ)・pmdec [mas/年], mag(V),
    sao(無ければ -1), zc(2 番目の星表が ZC(コード 90)ならその番号、無ければ -1)。"""
    rows = []
    with gzip.open(RAW / "xz" / "I201" / "j2000.dat.gz", "rt", encoding="latin-1") as f:
        for line in f:
            line = line.rstrip("\r\n").ljust(125)
            ra = (int(line[21:23]) + int(line[23:25]) / 60 + float(line[25:31]) / 3600) * 15
            de = (-1 if line[38] == "-" else 1) * (int(line[39:41]) + int(line[41:43]) / 60 + float(line[43:48]) / 3600)
            pr, pd = _f(line[31:38]), _f(line[48:55])   # [時間の秒/世紀]・[″/世紀]
            rows.append((int(line[1:6]), ra, de, pr * 150 * math.cos(math.radians(de)), pd * 10, _f(line[17:21]),
                         _i(line[70:76]), _i(line[65:70]) if line[63:65] == "90" else -1))
    return _cols(rows, ["xz", "ra", "dec", "pmra", "pmdec", "mag", "sao", "zc"])


def xz80p():
    """Soma の XZ80P(1999。sorry.vse.cz で配られていたものの Wayback Machine に保存されたコピー xz80p.zip の XZ80P): xz, ra, dec [度、J2000、
    元期 J2000], pmra(×cosδ)・pmdec [mas/年], mag(V), sao, zc(無ければ -1)。欄の位置は XZ80P.TXT の 2 章。
    XZ80Q で黄道から 7° より離れているので削除された 168 星の位置に使う(XZ80N の位置を HIP・ACT・PPM で置き換え、SAO などの
    番号を元の星表と照合し直した版。番号 32222 以上は XZ94F から取り込んだもの)。"""
    rows = []
    with zipfile.ZipFile(RAW / "xz" / "xz80p" / "xz80p.zip") as z:
        for line in z.read("XZ80P").decode("latin-1").split("\r\n"):
            if len(line) < 63 or line[0] != "X":
                continue
            line = line.ljust(151)
            ra = (int(line[25:27]) + int(line[27:29]) / 60 + float(line[29:36]) / 3600) * 15
            de = (-1 if line[44] == "-" else 1) * (int(line[45:47]) + int(line[47:49]) / 60 + float(line[49:55]) / 3600)
            pr, pd = _f(line[36:44]), _f(line[55:63])   # [時間の秒/世紀]・[″/世紀]
            rows.append((int(line[1:6]), ra, de, pr * 150 * math.cos(math.radians(de)), pd * 10, _f(line[19:24]),
                         _i(line[141:147]), _i(line[147:151])))
    return _cols(rows, ["xz", "ra", "dec", "pmra", "pmdec", "mag", "sao", "zc"])


def zc_robertson():
    """ZC(Robertson 1940)を Schlyter が電子化した zc.zip(https://stjarnhimlen.se/zc/): zc, ra, dec [度、FK5 の J2000 分点、元期
    ZC_EPOCH], mag, sao(無ければ -1), dm(BD・SD・CD の番号)。位置は原本を電子化した ZC1950.DAT の B1950 の位置を、固有運動 0 として
    FK5 に変換したもの。sao と dm は ZCNAM.DAT。ILOC の ZC 2000.0 を電子化した ZC2000.DAT は使わない(ZC1950.DAT とは 99% が 0.3″
    以内で合うが、1654↔1655・1805↔1806・2421↔2422 の中身が入れ替わっていて、ZCNAM.DAT の SAO の欄も同じように入れ替わって
    いる。DM の欄は ZC1950.DAT と合う)。SAO の番号は ZC1950.DAT の位置で確かめてから使うこと。"""
    with zipfile.ZipFile(RAW / "zc" / "zc.zip") as z:
        z50 = z.read("ZC1950.DAT").decode("cp437").splitlines()[3:]
        nam = z.read("ZCNAM.DAT").decode("cp437").splitlines()[2:]
    rows = {}
    for line in z50:
        if not line.strip():
            continue
        ra = (max(_i(line[10:12]), 0) + max(_i(line[12:14]), 0) / 60 + float(line[14:20]) / 3600) * 15
        de = (-1 if line[41] == "-" else 1) * (max(_i(line[42:44]), 0) + max(_i(line[44:46]), 0) / 60 + float(line[46:51]) / 3600)
        rows[int(line[0:4])] = [ra, de, _f(line[5:9])]
    for line in nam:
        if line.strip():
            rows[int(line[0:6])] += [_i(line[20:32]) if line[20:32].strip() not in ("", "0") else -1, line[6:20].strip()]
    assert sorted(rows) == list(range(1, ZC_N + 1)), "zc.zip の ZC の番号がそろっていない"
    k = np.arange(1, ZC_N + 1)
    ra, de, _, _ = fk4_to_fk5(np.array([rows[i][0] for i in k]), np.array([rows[i][1] for i in k]), 0.0, 0.0)
    return {"zc": k, "ra": ra, "dec": de, "mag": np.array([rows[i][2] for i in k]), "sao": np.array([rows[i][3] for i in k]),
            "dm": np.array([rows[i][4] for i in k])}


def sao(deleted=False):
    """SAO(I/131A): sao, ra, dec [度、J2000(FK5)], pmra(×cosδ)・pmdec [mas/年], vmag, pmag(無ければ NaN), hd(無ければ -1)、
    deleted(削除フラグのある星)。deleted=False なら削除された星(delFlag = D)は除く。削除された星の行は B1950(FK4)の位置と
    固有運動までしか無い(HD の番号も無い)ので、FK5 の J2000 に変換する(SAO 自身の J2000 の値と比べると、ほかの星で中央値 0.1″ 合う)。"""
    rows, old = [], []
    with gzip.open(RAW / "sao" / "sao.dat.gz", "rt", encoding="latin-1") as f:
        for line in f:
            v, p = _f(line[80:84]), _f(line[76:80])
            v, p = (math.nan if v >= 99 else v), (math.nan if p >= 99 else p)
            if line[6] == "D":
                if deleted:
                    rb = (int(line[7:9]) + int(line[9:11]) / 60 + float(line[11:17]) / 3600) * 15
                    db = (-1 if line[41] == "-" else 1) * (int(line[42:44]) + int(line[44:46]) / 60 + float(line[46:51]) / 3600)
                    old.append((int(line[0:6]), rb, db, _f(line[17:24]), _f(line[51:57]), v, p))
                continue
            ra = (int(line[150:152]) + int(line[152:154]) / 60 + float(line[154:160]) / 3600) * 15
            de = (-1 if line[167] == "-" else 1) * (int(line[168:170]) + int(line[170:172]) / 60 + float(line[172:177]) / 3600)
            hd = line[117:123].strip()
            rows.append((int(line[0:6]), ra, de, float(line[160:167]) * 15000 * math.cos(math.radians(de)),
                         _f(line[177:183]) * 1000, v, p, int(hd) if hd.isdigit() else -1, False))
    if old:
        o = _cols(old, ["sao", "ra", "dec", "pmra", "pmdec", "vmag", "pmag"])
        ra, de, pmra, pmde = fk4_to_fk5(o["ra"], o["dec"], np.nan_to_num(o["pmra"]), np.nan_to_num(o["pmdec"]))
        rows += [(int(n), a, d, pa_, pd_, v, p, -1, True)
                 for n, a, d, pa_, pd_, v, p in zip(o["sao"], ra, de, pmra, pmde, o["vmag"], o["pmag"])]
        rows.sort()
    return _cols(rows, ["sao", "ra", "dec", "pmra", "pmdec", "vmag", "pmag", "hd", "deleted"])
