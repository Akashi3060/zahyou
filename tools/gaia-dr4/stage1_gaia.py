"""ステップ 1: DR4 の gaia_source から G < 17 の星を抜き、連星の解で空になった固有運動を NSS の表から補い、
UCAC4 と同じ 0.2° のゾーンごとに分けて work\\g17\\ に書く。
  python stage1_gaia.py [--sample]    --sample は一部のファイル(work\\sample_files.txt か、取れている最初の 20 本)だけで試す
列: source_id, ra, dec(元期 J2017.5、度), pmra, pmdec(mas/年、空なら NULL), g, pm_src(0 = gaia_source, 1 = NSS で補った, 2 = 無し), zone(1〜900)"""
import shutil
import sys
import time

from common import G_CAND, N_ZONE, RAW, WORK, ZONE_DEG, duck, posix


def verified_files(name):
    vf = RAW / name / "_verified.txt"
    rels = [r for r in vf.read_text(encoding="utf-8").split() if r.endswith(".parquet")]
    return [posix(RAW / name / r) for r in rels]


def main():
    sample = "--sample" in sys.argv
    t0 = time.time()
    con = duck()
    gs = verified_files("gaia_source")
    acc = verified_files("nss_acceleration_astro")
    tbo = verified_files("nss_two_body_orbit")
    if sample:
        # サンプル実行は一部のファイルだけ(全体は数十分かかる)。work の sample_files.txt があればそれを使う
        lst = WORK / "sample_files.txt"
        if lst.exists():
            gs = [posix(RAW / "gaia_source" / r) for r in lst.read_text(encoding="utf-8").split()]
        else:
            gs = gs[:20]
    else:
        total = sum(1 for line in (RAW / "manifest" / "gaia_source_md5.txt").read_text().splitlines() if line.strip())
        if len(gs) != total:
            sys.exit(f"gaia_source が揃っていない: {len(gs)}/{total}")
    print(f"gaia_source {len(gs)} 本、NSS 加速度 {len(acc)} 本、NSS 軌道 {len(tbo)} 本")

    con.execute(f"""
        CREATE TEMP TABLE g AS
        SELECT source_id, ra, dec, pmra, pmdec, phot_g_mean_mag AS g, astrometry_origin
        FROM read_parquet({gs!r}, hive_partitioning = false)
        WHERE phot_g_mean_mag < {G_CAND}
    """)
    n, nd = con.execute("SELECT count(*), count(*) - count(DISTINCT source_id) FROM g").fetchone()
    print(f"G < {G_CAND}: {n:,} 行、重複 {nd:,}({time.time() - t0:.0f} 秒)")

    # 既知の問題: 連星の解を採った天体の一部は gaia_source の固有運動が空。値は NSS の表にある
    con.execute(f"""
        CREATE TEMP TABLE nss AS
        SELECT source_id, arg_min(pmra, solution_id) AS pmra, arg_min(pmdec, solution_id) AS pmdec FROM (
          SELECT solution_id, source_id, pmra, pmdec FROM read_parquet({acc!r}, hive_partitioning = false)
            WHERE solution_type = 'JerkColour' AND pmra IS NOT NULL
          UNION ALL
          SELECT solution_id, source_id, pmra, pmdec FROM read_parquet({tbo!r}, hive_partitioning = false)
            WHERE solution_type IN ('AstroSpectroSB2', 'OrbitalPoorlyConstrained') AND pmra IS NOT NULL
        ) GROUP BY source_id
    """)
    print("NSS で補える天体:", con.execute("SELECT count(*) FROM nss").fetchone()[0])

    out = WORK / ("g17_sample" if sample else "g17")
    if out.exists():
        shutil.rmtree(out)
    con.execute(f"""
        COPY (
          SELECT g.source_id, g.ra, g.dec,
                 coalesce(g.pmra, n.pmra) AS pmra, coalesce(g.pmdec, n.pmdec) AS pmdec,
                 CAST(g.g AS FLOAT) AS g,
                 CAST(CASE WHEN g.pmra IS NOT NULL THEN 0 WHEN n.pmra IS NOT NULL THEN 1 ELSE 2 END AS TINYINT) AS pm_src,
                 CAST(least({N_ZONE}, greatest(1, floor((g.dec + 90) / {ZONE_DEG}) + 1)) AS SMALLINT) AS zone
          FROM (SELECT DISTINCT ON (source_id) * FROM g ORDER BY source_id) g
          LEFT JOIN nss n ON n.source_id = g.source_id
        ) TO '{posix(out)}' (FORMAT parquet, PARTITION_BY (zone), COMPRESSION zstd)
    """)
    stats = con.execute(f"""
        SELECT count(*), sum((g <= 16)::INT), sum((pm_src = 1)::INT), sum((pm_src = 2)::INT),
               sum((pm_src = 2 AND g <= 16)::INT), sum((pm_src = 1 AND g <= 16)::INT)
        FROM read_parquet('{posix(out)}/*/*.parquet', hive_partitioning = true)
    """).fetchone()
    print("書いた行 {:,}(G≤16 {:,})、NSS で補った {:,}、固有運動なし {:,}(G≤16 で 補った {:,}・なし {:,})".format(
        stats[0], stats[1], stats[2], stats[3], stats[5], stats[4]))
    print(f"終わり {time.time() - t0:.0f} 秒")


if __name__ == "__main__":
    main()
