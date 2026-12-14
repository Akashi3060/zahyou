"""位置を固有運動で別の元期に換算する処理(numpy、ベクトルで計算するので極の近くでも壊れない)。"""
import numpy as np

MAS = np.pi / 180 / 3.6e6  # 1 mas [rad]


def propagate(ra_deg, dec_deg, pmra, pmdec, dt_yr):
    """ra, dec [度] を固有運動 pmra(赤経方向 × cosδ)・pmdec [mas/年] で dt_yr 年後の位置に換算する。視差と視線速度は無視する。"""
    a = np.radians(np.asarray(ra_deg, dtype=np.float64))
    d = np.radians(np.asarray(dec_deg, dtype=np.float64))
    pmra = np.nan_to_num(np.asarray(pmra, dtype=np.float64))
    pmdec = np.nan_to_num(np.asarray(pmdec, dtype=np.float64))
    dt = np.asarray(dt_yr, dtype=np.float64)
    ca, sa, cd, sd = np.cos(a), np.sin(a), np.cos(d), np.sin(d)
    p = np.stack([cd * ca, cd * sa, sd])
    e_ra = np.stack([-sa, ca, np.zeros_like(a)])
    e_de = np.stack([-sd * ca, -sd * sa, cd])
    q = p + (pmra * MAS * dt) * e_ra + (pmdec * MAS * dt) * e_de
    q /= np.linalg.norm(q, axis=0)
    ra2 = np.degrees(np.arctan2(q[1], q[0])) % 360.0
    dec2 = np.degrees(np.arcsin(np.clip(q[2], -1, 1)))
    return ra2, dec2


def unit(ra_deg, dec_deg):
    a = np.radians(np.asarray(ra_deg, dtype=np.float64))
    d = np.radians(np.asarray(dec_deg, dtype=np.float64))
    cd = np.cos(d)
    return np.column_stack([cd * np.cos(a), cd * np.sin(a), np.sin(d)])


def chord(arcsec):
    """角距離 [″] → 単位球上の弦の長さ。"""
    return 2 * np.sin(np.radians(arcsec / 3600.0) / 2)


def chord_to_arcsec(c):
    return np.degrees(2 * np.arcsin(np.clip(np.asarray(c) / 2, 0, 1))) * 3600.0


# FK4(B1950.0)→ FK5(J2000.0)。SLALIB の sla_FK425(Standish 1982 / Aoki ほか 1983)と同じ計算
_FK425_A = np.array([-1.62557e-6, -0.31919e-6, -0.13843e-6, +1.245e-3, -1.580e-3, -0.659e-3])
_FK425_EM = np.array([
    [+0.9999256782, -0.0111820611, -0.0048579477, +0.00000242395018, -0.00000002710663, -0.00000001177656],
    [+0.0111820610, +0.9999374784, -0.0000271765, +0.00000002710663, +0.00000242397878, -0.00000000006587],
    [+0.0048579479, -0.0000271474, +0.9999881997, +0.00000001177656, -0.00000000006582, +0.00000242410173],
    [-0.000551, -0.238565, +0.435739, +0.99994704, -0.01118251, -0.00485767],
    [+0.238514, -0.002667, -0.008541, +0.01118251, +0.99995883, -0.00002718],
    [-0.435623, +0.012254, +0.002117, +0.00485767, -0.00002714, +1.00000956],
])


def fk4_to_fk5(ra_deg, dec_deg, pmra_s, pmdec_as):
    """FK4 の B1950.0 の位置と固有運動(赤経 [時間の秒/回帰年]、赤緯 [″/回帰年])を、FK5 の J2000.0 の位置 [度] と
    固有運動(pmra は ×cosδ、[mas/ユリウス年])へ。視差と視線速度は 0 とする。"""
    pmf = 100 * 60 * 60 * 360 / (2 * np.pi)  # rad/年 → ″/世紀
    r = np.radians(np.asarray(ra_deg, float))
    d = np.radians(np.asarray(dec_deg, float))
    ur = np.radians(np.asarray(pmra_s, float) * 15 / 3600) * pmf
    ud = np.radians(np.asarray(pmdec_as, float) / 3600) * pmf
    sr, cr, sd, cd = np.sin(r), np.cos(r), np.sin(d), np.cos(d)
    x, y, z = cr * cd, sr * cd, sd
    v1 = np.stack([x, y, z, -ur * y - cr * sd * ud, ur * x - sr * sd * ud, cd * ud])
    a = _FK425_A[:, None]
    w = (v1[:3] * a[:3]).sum(0)
    wd = (v1[:3] * a[3:]).sum(0)
    v2 = np.empty_like(v1)
    v2[:3] = v1[:3] - a[:3] + w * v1[:3]
    v2[3:] = v1[3:] - a[3:] + wd * v1[:3]
    x, y, z, xd, yd, zd = _FK425_EM @ v2
    rxysq = x * x + y * y
    rxy = np.sqrt(rxysq)
    ra = np.degrees(np.arctan2(y, x)) % 360
    de = np.degrees(np.arctan2(z, rxy))
    ur = (x * yd - y * xd) / rxysq
    ud = (zd * rxysq - z * (x * xd + y * yd)) / ((rxysq + z * z) * rxy)
    # ″/世紀 → mas/年。ur は赤経の角速度なので、×cosδ にする
    return ra, de, ur * 10 * np.cos(np.radians(de)), ud * 10
