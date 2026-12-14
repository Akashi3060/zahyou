"""ステップ 1c: UCAC4 の暗い星の近くにある、G ≥ 17(または G の無い)DR4 の星を抜き出す。
ステップ 3 で G < 17 の星と対応付けられなかった UCAC4 の星を、もっと暗い DR4 の星と対応付けるため(pass 9〜12)。
対象の UCAC4 の星は magm が FAINT_MAGM より暗いか magm の無い星(G - magm の差は 2 等未満しか認めないので、
それより明るい星の相手が G ≥ 17 になることはない)。その J2017.5 の位置か平均元期の位置から R_ARCSEC 以内の星を残す。
  python stage1c_faint.py
出力: work\\g_faint\\zone=Z\\*.parquet(列はステップ 1 と同じ)"""
import concurrent.futures as cf
import shutil
import sys
import time

import numpy as np
import pyarrow as pa
import pyarrow.compute as pc
import pyarrow.parquet as pq
from scipy.spatial import cKDTree

import stage3_ucac4 as s3
from astro import chord, propagate, unit
from common import G_CAND, N_ZONE, RAW, WORK, ZONE_DEG, duck, posix
from stage1_gaia import verified_files

FAINT_MAGM = 14.5
R_ARCSEC = 4.0


def ucac_points(z):
    """ゾーン z の暗い UCAC4 の星の J2017.5 の位置と平均元期の位置(単位ベクトル)。"""
    a = np.fromfile(RAW / "ucac4_u4b" / f"z{z:03d}", dtype=s3.U4)
    ra, de, _, _, _, magm = s3.ucac_positions(a)
    m = np.isnan(magm) | (magm > FAINT_MAGM)
    ra0, de0, pmra, pmde = s3.ucac_pm(a[m])
    ep = 1900 + (a["cepra"][m].astype(np.float64) + a["cepdc"][m].astype(np.float64)) / 200.0
    rc, dc = propagate(ra0, de0, pmra, pmde, ep - 2000.0)
    return np.concatenate([unit(ra[m], de[m]), unit(rc, dc)]).astype(np.float32), int(m.sum())


def main():
    t0 = time.time()
    s3.HPM = s3.load_hpm()
    pts, n = [], 0
    with cf.ThreadPoolExecutor(8) as ex:
        for p, k in ex.map(ucac_points, range(1, N_ZONE + 1)):
            pts.append(p)
            n += k
    pts = np.concatenate(pts)
    print(f"UCAC4 の暗い星 {n:,}(点 {len(pts):,})、{time.time() - t0:.0f} 秒", flush=True)
    tree = cKDTree(pts.astype(np.float64), balanced_tree=False, compact_nodes=False)
    del pts
    print(f"木を作った {time.time() - t0:.0f} 秒", flush=True)
    r = chord(R_ARCSEC)

    def scan(path):
        t = pq.read_table(path, columns=["source_id", "ra", "dec", "pmra", "pmdec", "phot_g_mean_mag"])
        g = t.column("phot_g_mean_mag")
        t = t.filter(pc.or_kleene(pc.greater_equal(g, G_CAND), pc.is_null(g)))
        if not t.num_rows:
            return None, 0
        u = unit(t.column("ra").to_numpy(), t.column("dec").to_numpy())
        d, _ = tree.query(u, k=1, distance_upper_bound=r)
        keep = np.isfinite(d)
        return (t.filter(pa.array(keep)) if keep.any() else None), t.num_rows

    files = verified_files("gaia_source")
    total = sum(1 for line in (RAW / "manifest" / "gaia_source_md5.txt").read_text().splitlines() if line.strip())
    if len(files) != total:
        sys.exit(f"gaia_source が揃っていない: {len(files)}/{total}")
    out, seen = [], 0
    with cf.ThreadPoolExecutor(8) as ex:
        for i, (t, k) in enumerate(ex.map(scan, files)):
            seen += k
            if t is not None:
                out.append(t)
            if (i + 1) % 200 == 0:
                print(f"{i + 1}/{len(files)} 本: G ≥ {G_CAND} の星 {seen:,} 中 {sum(x.num_rows for x in out):,} を残した"
                      f"({time.time() - t0:.0f} 秒)", flush=True)
    tab = pa.concat_tables(out)
    print(f"残した星 {tab.num_rows:,}({time.time() - t0:.0f} 秒)", flush=True)

    con = duck()
    acc = verified_files("nss_acceleration_astro")
    tbo = verified_files("nss_two_body_orbit")
    con.register("f", tab)
    con.execute(f"""
        CREATE TEMP TABLE nss AS
        SELECT source_id, arg_min(pmra, solution_id) AS pmra, arg_min(pmdec, solution_id) AS pmdec FROM (
          SELECT solution_id, source_id, pmra, pmdec FROM read_parquet({acc!r}, hive_partitioning = false)
            WHERE solution_type = 'JerkColour' AND pmra IS NOT NULL
          UNION ALL
          SELECT solution_id, source_id, pmra, pmdec FROM read_parquet({tbo!r}, hive_partitioning = false)
            WHERE solution_type IN ('AstroSpectroSB2', 'OrbitalPoorlyConstrained') AND pmra IS NOT NULL
        ) SEMI JOIN f USING (source_id) GROUP BY source_id
    """)
    dst = WORK / "g_faint"
    if dst.exists():
        shutil.rmtree(dst)
    con.execute(f"""
        COPY (
          SELECT f.source_id, f.ra, f.dec, coalesce(f.pmra, n.pmra) AS pmra, coalesce(f.pmdec, n.pmdec) AS pmdec,
                 CAST(f.phot_g_mean_mag AS FLOAT) AS g,
                 CAST(CASE WHEN f.pmra IS NOT NULL THEN 0 WHEN n.pmra IS NOT NULL THEN 1 ELSE 2 END AS TINYINT) AS pm_src,
                 CAST(least({N_ZONE}, greatest(1, floor((f.dec + 90) / {ZONE_DEG}) + 1)) AS SMALLINT) AS zone
          FROM (SELECT DISTINCT ON (source_id) * FROM f ORDER BY source_id) f
          LEFT JOIN nss n ON n.source_id = f.source_id
        ) TO '{posix(dst)}' (FORMAT parquet, PARTITION_BY (zone), COMPRESSION zstd)
    """)
    s = con.execute(f"""SELECT count(*), sum((g IS NULL)::INT), sum((pm_src = 2)::INT), sum((g < 18)::INT), sum((g < 19)::INT)
                        FROM read_parquet('{posix(dst)}/*/*.parquet', hive_partitioning = true)""").fetchone()
    print("書いた {:,}(G なし {:,}、固有運動なし {:,}、G < 18 {:,}、G < 19 {:,})".format(*s))
    print(f"終わり {time.time() - t0:.0f} 秒")


if __name__ == "__main__":
    main()
