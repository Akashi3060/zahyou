"""zahyou のクロスマッチ表(gaia-dr4-g16.zgaia)のファイル形式。書く側(stage4)と、確かめる側の読み取りが使う。

すべてリトルエンディアン。各セクションは 8 バイト境界から始まる。
ヘッダー(4096 バイト):
   0  magic        b"ZGAIADR4"
   8  version      u32 = 3
  12  n_bands      u32 = 900(赤緯 0.2° ごとの赤緯帯。赤緯帯 b は [-90 + 0.2 b, -90 + 0.2 (b + 1)))
  16  n_stars      u64
  24  n_cells      u32
  28  hip_len      u32(HIP の番号の上限 + 1)
  32  n_tyc        u32
  36  ucac_total   u32(UCAC4 の全星数)
  40  epoch        f64 = 2017.5(位置の元期)
  48  gmax         f32 = 16.0
  52  notice_len   u32(出典の文の長さ)
  56  n_alt        u32(位置が Gaia DR4 でない星の数)
  60  sao_len      u32(SAO の番号の上限 + 1)
  64  xz_len       u32(XZ の番号の上限 + 1)
  68  zc_len       u32(ZC の番号の上限 + 1)
  72  offsets      u64 × 18(下の SECTIONS の順)
 216  build        64 バイトの ASCII(作った日など)
セクション:
  band_first_cell u32[n_bands + 1]   赤緯帯 b のセルは band_first_cell[b] .. band_first_cell[b + 1]
  cell_start      u32[n_cells + 1]   セル c の星は cell_start[c] .. cell_start[c + 1]。赤緯帯の中のセルは赤経を等分
  ra              i32[n_stars]       赤経 [mas]、元期 2017.5
  dec             i32[n_stars]       赤緯 [mas]
  pmra            i16[n_stars]       固有運動 赤経方向 × cosδ [mas/年]。-32768 = 不明
  pmdec           i16[n_stars]       [mas/年]。-32768 = 不明
  gmag            u16[n_stars]       下 15 ビット = (等級 + 2) [mmag](0x7FFF = 不明。-2 等から 30.7 等まで入る)。
                                     最上位ビット = 位置が Gaia DR4 ではない(alt_idx に載っている)。
                                     等級は位置の出典の星表のもの(Gaia は G、Hipparcos は Hp、Tycho は VT、UCAC4 は magm、
                                     XZ80Q・XZ80N・XZ80P・SAO は V、ZC は原本の等級。SIMBAD の位置の星は不明)
  alt_idx         u32[n_alt]         位置が Gaia DR4 でない星の番号(昇順)
  alt_src         u8[n_alt]          その星の位置の出典(下の SRC。位置は固有運動で元期 2017.5 に換算したもの)
  hip_idx         u32[hip_len]       HIP 番号 → 星の番号(0xFFFFFFFF = 無し)
  tyc_key         u32[n_tyc]         (tyc1 << 17) | (tyc2 << 3) | tyc3 の昇順(tyc3 は 0〜7)
  tyc_idx         u32[n_tyc]
  ucac_zone_start u32[901]           ゾーン z(1〜900)の星は ucac_idx[ucac_zone_start[z - 1] .. ucac_zone_start[z]]、番号順
  ucac_idx        u32[ucac_total]    UCAC4 の星 → 星の番号(0xFFFFFFFF = 無し)
  sao_idx         u32[sao_len]       SAO 番号 → 星の番号(0xFFFFFFFF = 無し、0xFFFFFFFE = 番号はあるが位置のデータが無い)
  xz_idx          u32[xz_len]        XZ 番号(XZ80Q)→ 星の番号(同上)
  zc_idx          u32[zc_len]        ZC 番号(Robertson の黄道帯星表)→ 星の番号(同上)
  notice          UTF-8 の出典とライセンスの文
"""
import struct

import numpy as np

MAGIC = b"ZGAIADR4"
VERSION = 3
HEADER = 4096
# 位置の出典(alt_src)。0 = Gaia DR4 は alt_idx に載らない
SRC = {"dr4": 0, "dr3": 1, "hip2": 2, "hip1": 3, "tycho2": 4, "tycho1": 5, "ucac4": 6, "xz80q": 7, "sao": 8, "simbad": 9,
       "xz80n": 10, "xz80p": 11, "zc": 12}
SRC_NAME = {v: k for k, v in SRC.items()}
SRC_LABEL = {"dr4": "Gaia DR4", "dr3": "Gaia DR3", "hip2": "Hipparcos(2007 年版)", "hip1": "Hipparcos(1997 年版)",
             "tycho2": "Tycho-2", "tycho1": "Tycho-1", "ucac4": "UCAC4", "xz80q": "XZ80Q", "sao": "SAO", "simbad": "SIMBAD",
             "xz80n": "XZ80N", "xz80p": "XZ80P", "zc": "ZC"}
N_BANDS = 900
BAND_DEG = 0.2
NONE = 0xFFFFFFFF
EMPTY = 0xFFFFFFFE   # sao_idx・xz_idx・zc_idx: 星表に番号はあるが、位置のデータがどこにも無い(削除・空のレコードなど)
PM_NONE = -32768
G_NONE = 0x7FFF
MAG_OFFSET = 2.0   # gmag には 等級 + MAG_OFFSET を mmag で入れる(Tycho-2 のいちばん明るい星は -1.1 等)
NOT_DR4 = 0x8000
SECTIONS = ["band_first_cell", "cell_start", "ra", "dec", "pmra", "pmdec", "gmag", "alt_idx", "alt_src",
            "hip_idx", "tyc_key", "tyc_idx", "ucac_zone_start", "ucac_idx", "sao_idx", "xz_idx", "zc_idx", "notice"]
DTYPES = {"band_first_cell": "<u4", "cell_start": "<u4", "ra": "<i4", "dec": "<i4", "pmra": "<i2", "pmdec": "<i2",
          "gmag": "<u2", "alt_idx": "<u4", "alt_src": "u1", "hip_idx": "<u4", "tyc_key": "<u4", "tyc_idx": "<u4",
          "ucac_zone_start": "<u4", "ucac_idx": "<u4", "sao_idx": "<u4", "xz_idx": "<u4", "zc_idx": "<u4"}
HEAD_FMT = "<8sIIQIIIIdfIIIII18Q64s"
assert struct.calcsize(HEAD_FMT) == 280


def band_ncell():
    """赤緯帯ごとのセルの数(赤経方向の幅がおよそ 0.2° になるように)。"""
    centers = -90 + BAND_DEG * (np.arange(N_BANDS) + 0.5)
    return np.maximum(1, np.floor(1800 * np.cos(np.radians(centers)))).astype(np.int64)


def tyc_key(t1, t2, t3):
    """TYC 番号のキー。tyc3 は Tycho の星表では 1〜4 だが、SIMBAD には 0・5・7 の名前もあるので 3 ビットにしてある。"""
    return (np.asarray(t1, np.uint32) << 17) | (np.asarray(t2, np.uint32) << 3) | np.asarray(t3, np.uint32)


def cell_of(ra_deg, dec_deg, first):
    b = np.clip(np.floor((np.asarray(dec_deg) + 90) / BAND_DEG).astype(np.int64), 0, N_BANDS - 1)
    nc = first[b + 1] - first[b]
    c = np.minimum(np.floor(np.asarray(ra_deg) % 360.0 / 360.0 * nc).astype(np.int64), nc - 1)
    return first[b] + c


class Reader:
    """確かめるための読み取り(全部をメモリに読む)。"""

    def __init__(self, path):
        self.path = path
        with open(path, "rb") as f:
            h = f.read(HEADER)
        v = struct.unpack_from(HEAD_FMT, h)
        assert v[0] == MAGIC, v[0]
        assert v[1] == VERSION, f"形式のバージョン {v[1]}"
        (_, self.version, self.n_bands, self.n_stars, self.n_cells, self.hip_len, self.n_tyc, self.ucac_total,
         self.epoch, self.gmax, self.notice_len, self.n_alt, self.sao_len, self.xz_len, self.zc_len) = v[:15]
        self.off = dict(zip(SECTIONS, v[15:15 + len(SECTIONS)]))
        self.build = v[15 + len(SECTIONS)].rstrip(b"\0").decode()
        counts = {"band_first_cell": self.n_bands + 1, "cell_start": self.n_cells + 1, "ra": self.n_stars,
                  "dec": self.n_stars, "pmra": self.n_stars, "pmdec": self.n_stars, "gmag": self.n_stars,
                  "alt_idx": self.n_alt, "alt_src": self.n_alt, "hip_idx": self.hip_len, "tyc_key": self.n_tyc, "tyc_idx": self.n_tyc, "ucac_zone_start": 901,
                  "ucac_idx": self.ucac_total, "sao_idx": self.sao_len, "xz_idx": self.xz_len, "zc_idx": self.zc_len}
        self.a = {k: np.memmap(path, dtype=DTYPES[k], mode="r", offset=self.off[k], shape=(n,)) for k, n in counts.items()}
        with open(path, "rb") as f:
            f.seek(self.off["notice"])
            self.notice = f.read(self.notice_len).decode("utf-8")

    def source_code(self, idx):
        """星の番号(配列も可)→ 位置の出典の番号(SRC)。alt_idx に無いのに最上位ビットが立っている星は -1。"""
        idx = np.asarray(idx, np.int64)
        not4 = (self.a["gmag"][idx] & NOT_DR4) != 0
        ai = self.a["alt_idx"]
        if not len(ai):
            return np.where(not4, -1, 0)
        j = np.minimum(np.searchsorted(ai, idx), len(ai) - 1)
        code = np.where(ai[j] == idx, self.a["alt_src"][j].astype(np.int64), -1)
        return np.where(not4, code, 0)

    def source(self, idx):
        """星の番号(配列も可)→ 位置の出典 "dr4"・"dr3"・"hip2"・"hip1"・"tycho2"・"tycho1"・"ucac4"・"xz80q"・"sao"。"""
        c = self.source_code(idx)
        names = np.array([SRC_NAME[k] for k in range(len(SRC))] + ["?"])
        return names[np.where(c < 0, len(SRC), c)]

    def star(self, i):
        a = self.a
        g = int(a["gmag"][i])
        pr, pd = int(a["pmra"][i]), int(a["pmdec"][i])
        return {"index": int(i), "ra": a["ra"][i] / 3.6e6, "dec": a["dec"][i] / 3.6e6,
                "pm": None if pr == PM_NONE else (pr, pd), "g": None if g & G_NONE == G_NONE else (g & G_NONE) / 1000 - MAG_OFFSET,
                "source": str(self.source(i))}

    def hip(self, n):
        if n >= self.hip_len:
            return None
        i = int(self.a["hip_idx"][n])
        return None if i == NONE else self.star(i)

    def tyc(self, t1, t2, t3):
        k = int(tyc_key(t1, t2, t3))
        keys = self.a["tyc_key"]
        j = int(np.searchsorted(keys, k))
        if j < self.n_tyc and keys[j] == k:
            return self.star(int(self.a["tyc_idx"][j]))
        return None

    def ucac4(self, zone, num):
        s, e = int(self.a["ucac_zone_start"][zone - 1]), int(self.a["ucac_zone_start"][zone])
        if not 1 <= num <= e - s:
            return None
        i = int(self.a["ucac_idx"][s + num - 1])
        return None if i == NONE else self.star(i)

    def _numbered(self, sec, n):
        a = self.a[sec]
        if not 0 <= n < len(a):
            return None
        i = int(a[n])
        return None if i in (NONE, EMPTY) else self.star(i)

    def sao(self, n):
        return self._numbered("sao_idx", n)

    def xz(self, n):
        return self._numbered("xz_idx", n)

    def zc(self, n):
        return self._numbered("zc_idx", n)
