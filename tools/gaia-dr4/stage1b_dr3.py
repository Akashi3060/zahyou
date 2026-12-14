"""ステップ 1b: Gaia DR3 の G < 17 の星(download_dr3.py で取ったもの)を DR4 と対応付け、DR4 に無い星(DR3 だけにある星)を抜き出す。
DR3 → DR4 は公式の gaiadr4.dr3_neighbourhood で、次のどれかを対応とみなす(dr3_to_dr4()。ステップ 2 も同じ関数を使う):
  - probable_match
  - OK_MAS 以内
  - いちばん近い DR4 の星が NEAR_MAS 以内で、等級の差(magnitude_difference)が NEAR_DMAG 未満、かつその DR4 の星が
    ほかの DR3 の星の probable_match でない(probable_match の付かない同じ星が多い。DR3 の固有運動の誤差や二重星で
    位置が 0.1″ ほどずれる。等級の差の中央値は 0.02 等)
対応の無い DR3 の星は、DR3 の位置を DR3 の固有運動で J2017.5 に換算して、ステップ 2〜4 で DR4 の星の代わりに使う
(DR4 に対応のある星を先に探し、見つからないときだけ使う)。
ステップ 1 の後に実行する。
出力(work\\):
  dr3_dr4.parquet       dr3, dr4, ang(mas), probable, ok(対応とみなすか), near(3 つめの条件で対応とみなしたか)。
                        DR3 の G < 17 の星のうち、DR4 の近くの星があるもの全部
  g17_dr3\\zone=Z\\*.parquet  DR3 だけにある星: source_id(DR3 の番号), ra, dec(J2017.5), pmra, pmdec, g, near_mas(いちばん近い
                        DR4 の星までの角距離。2″ 以内に無ければ NULL), zone"""
import shutil
import time
import warnings

import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq

from astro import propagate
from common import GAIA_EPOCH, N_ZONE, RAW, WORK, ZONE_DEG, duck, posix
from stage2_hiptyc import dr3n_files

DR3_EPOCH = 2016.0
OK_MAS = 60.0       # probable_match でなくてもこの角距離 [mas] より近ければ対応とみなす
NEAR_MAS = 500.0    # いちばん近い DR4 の星がこの角距離 [mas] 以内で
NEAR_DMAG = 0.5     # 等級の差がこれ未満で、ほかの DR3 の星の probable_match でなければ対応とみなす

warnings.filterwarnings("ignore", message="Arrow output on a DB-API result")


def dr3_to_dr4(con, need, out):
    """テーブル need(列 dr3)の DR3 の星を DR4 に対応付け、テーブル out(dr3, dr4, ang, probable, ok, near)を作る。
    dr4 は、対応があればその DR4 の星(probable_match を優先し、同じなら近い方。3 つめの条件ならいちばん近い星)、
    無ければいちばん近い DR4 の星。"""
    files = dr3n_files()
    con.execute(f"""
        CREATE OR REPLACE TEMP TABLE _nb AS
        SELECT n.dr3_source_id AS dr3, n.source_id AS dr4, n.angular_distance AS ang, n.magnitude_difference AS dm,
               n.probable_match AS prob
        FROM read_parquet({files!r}, hive_partitioning = false) n SEMI JOIN {need} ON {need}.dr3 = n.dr3_source_id
    """)
    con.execute(f"""
        CREATE OR REPLACE TEMP TABLE _c AS
        SELECT dr3,
               arg_min(dr4, (CASE WHEN prob THEN 0 ELSE 1e9 END) + ang) AS dr4_first,
               arg_min(dr4, ang) AS dr4_near, arg_min(dm, ang) AS dm_near, min(ang) AS ang,
               bool_or(prob) AS probable, bool_or(prob OR ang < {OK_MAS}) AS ok0
        FROM _nb GROUP BY dr3
    """)
    # 3 つめの条件の候補の DR4 の星が、ほかの DR3 の星の probable_match か(全部の DR3 の星を見る)
    con.execute(f"""
        CREATE OR REPLACE TEMP TABLE _taken AS
        SELECT DISTINCT n.source_id AS dr4 FROM read_parquet({files!r}, hive_partitioning = false) n
        SEMI JOIN (SELECT dr4_near AS dr4 FROM _c WHERE NOT ok0) c ON c.dr4 = n.source_id
        WHERE n.probable_match
    """)
    con.execute(f"""
        CREATE OR REPLACE TEMP TABLE {out} AS
        SELECT c.dr3, CASE WHEN c.ok0 THEN c.dr4_first ELSE c.dr4_near END AS dr4, c.ang, c.probable,
               c.ok0 OR near AS ok, near
        FROM (SELECT *, coalesce(NOT ok0 AND ang < {NEAR_MAS} AND abs(dm_near) < {NEAR_DMAG}
                                 AND dr4_near NOT IN (SELECT dr4 FROM _taken), false) AS near FROM _c) c
    """)
    con.execute("DROP TABLE _nb; DROP TABLE _c; DROP TABLE _taken")


def main():
    t0 = time.time()
    con = duck()
    dr3 = posix(RAW / "dr3_g17") + "/*.parquet"
    n3 = con.execute(f"SELECT count(*), count(DISTINCT source_id) FROM read_parquet('{dr3}')").fetchone()
    print(f"DR3 の G < 17 の星 {n3[0]:,}(重複なし {n3[1]:,})", flush=True)
    assert n3[0] == n3[1]
    con.execute(f"CREATE TEMP TABLE d3 AS SELECT source_id AS dr3 FROM read_parquet('{dr3}')")
    dr3_to_dr4(con, "d3", "d34")
    con.execute(f"COPY d34 TO '{posix(WORK / "dr3_dr4.parquet")}' (FORMAT parquet, COMPRESSION zstd)")
    s = con.execute("SELECT count(*), sum(ok::INT), sum(probable::INT), sum(near::INT) FROM d34").fetchone()
    print(f"DR4 の近くの星がある DR3 の星 {s[0]:,}、うち対応 {s[1]:,}(probable {s[2]:,}、"
          f"{NEAR_MAS:.0f} mas 以内で等級の合ういちばん近い星 {s[3]:,})、{time.time() - t0:.0f} 秒", flush=True)

    only = con.execute(f"""
        SELECT d.source_id, d.ra, d.dec, d.pmra, d.pmdec, d.g, CASE WHEN m.dr3 IS NULL THEN NULL ELSE m.ang END AS near_mas
        FROM read_parquet('{dr3}') d LEFT JOIN read_parquet('{posix(WORK / "dr3_dr4.parquet")}') m ON m.dr3 = d.source_id
        WHERE m.ok IS NULL OR NOT m.ok
    """).to_arrow_table()
    ra, de = propagate(only.column("ra").to_numpy(), only.column("dec").to_numpy(),
                       only.column("pmra").to_numpy(zero_copy_only=False), only.column("pmdec").to_numpy(zero_copy_only=False),
                       GAIA_EPOCH - DR3_EPOCH)
    zone = np.clip(np.floor((de + 90) / ZONE_DEG).astype(np.int64) + 1, 1, N_ZONE).astype(np.int16)
    out = pa.table({
        "source_id": only.column("source_id"), "ra": ra, "dec": de,
        "pmra": only.column("pmra"), "pmdec": only.column("pmdec"), "g": only.column("g"),
        "near_mas": only.column("near_mas"), "zone": zone,
    })
    dst = WORK / "g17_dr3"
    if dst.exists():
        shutil.rmtree(dst)   # 前の回にだけ星があったゾーンの空のフォルダーを残さない
    pq.write_to_dataset(out, dst, partition_cols=["zone"], existing_data_behavior="delete_matching")
    g = out.column("g").to_numpy(zero_copy_only=False)
    near = out.column("near_mas").to_numpy(zero_copy_only=False)
    print(f"DR3 だけにある星 {out.num_rows:,}(G ≤ 16 {int((g <= 16).sum()):,})。"
          f"DR4 の星が 2″ 以内に無い {int(np.isnan(near.astype(float)).sum()):,}・ある {int((~np.isnan(near.astype(float))).sum()):,}"
          f"、{time.time() - t0:.0f} 秒")


if __name__ == "__main__":
    main()
