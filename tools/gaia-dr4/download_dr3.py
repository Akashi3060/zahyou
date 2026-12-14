"""Gaia DR3 の G < 17 の星(source_id・位置・固有運動・G)を ESA の Gaia アーカイブ(TAP の非同期クエリ)から取る。
DR4 に無い星(DR3 だけにある星)を見つけて星表番号と対応付けるため(ステップ 1b〜3)と、zahyou のオンラインの問い合わせ
(VizieR の Gaia DR3)と同じ方法との比較のため。
source_id の範囲で分けて問い合わせ、1 回の行数が上限に当たったら範囲を 4 つに分けてやり直す。途中から再開できる。
  python download_dr3.py [並列数]
出力: <GAIA_DR4_ROOT>/raw/dr3_g17/r<始め>_<終わり>.parquet(source_id, ra, dec, pmra, pmdec, g)。元期は J2016.0"""
import concurrent.futures as cf
import gzip
import io
import sys
import threading
import time
import urllib.parse
import urllib.request

import pyarrow as pa
import pyarrow.csv as pacsv
import pyarrow.parquet as pq

from common import RAW

TAP = "https://gea.esac.esa.int/tap-server/tap/async"
UA = {"User-Agent": "zahyou-gaia-dr4-tools/1.0", "Accept-Encoding": "gzip"}
OUT = RAW / "dr3_g17"
G_MAX = 17.0
MAXREC = 2_000_000          # 1 回の問い合わせの行数の上限(これに当たったら分ける)
N_FIRST = 256               # 最初の分け方
SID_MAX = 12 * 4 ** 12 * 2 ** 35   # source_id の上限(HEALPix レベル 12 のピクセル数 × 2^35)
lock = threading.Lock()


def log(msg):
    with lock:
        print(time.strftime("%H:%M:%S"), msg, flush=True)


def http(url, data=None, timeout=300):
    req = urllib.request.Request(url, data=data, headers=UA)
    with urllib.request.urlopen(req, timeout=timeout) as r:
        b = r.read()
        if r.headers.get("Content-Encoding") == "gzip" or b[:2] == b"\x1f\x8b":
            b = gzip.decompress(b)
        return r.geturl(), b


def query(lo, hi):
    q = (f"SELECT source_id, ra, dec, pmra, pmdec, phot_g_mean_mag AS g FROM gaiadr3.gaia_source_lite "
         f"WHERE source_id >= {lo} AND source_id < {hi} AND phot_g_mean_mag < {G_MAX}")
    data = urllib.parse.urlencode({"REQUEST": "doQuery", "LANG": "ADQL", "FORMAT": "csv", "PHASE": "RUN",
                                   "MAXREC": str(MAXREC), "QUERY": q}).encode()
    job, _ = http(TAP, data)
    if job.rstrip("/").endswith("/async"):
        raise IOError("ジョブの URL が返らない")
    try:
        wait = 2.0
        while True:
            _, ph = http(job + "/phase", timeout=60)
            ph = ph.decode().strip()
            if ph == "COMPLETED":
                break
            if ph in ("ERROR", "ABORTED"):
                _, err = http(job + "/error", timeout=60)
                raise IOError(f"ジョブが {ph}: {err[:300]!r}")
            time.sleep(wait)
            wait = min(wait * 1.5, 20.0)
        _, body = http(job + "/results/result", timeout=1800)
    finally:
        try:
            http(job, urllib.parse.urlencode({"ACTION": "DELETE"}).encode(), timeout=60)
        except Exception:  # noqa: BLE001
            pass
    t = pacsv.read_csv(io.BytesIO(body), convert_options=pacsv.ConvertOptions(column_types={
        "source_id": pa.int64(), "ra": pa.float64(), "dec": pa.float64(), "pmra": pa.float64(), "pmdec": pa.float64(),
        "g": pa.float32()}))
    return t


def name(lo, hi):
    return f"r{lo:019d}_{hi:019d}"


def work(lo, hi):
    """範囲を 1 つ取る。返り値: 分けた子の範囲(取れたら空)と行数。"""
    dst = OUT / (name(lo, hi) + ".parquet")
    mark = OUT / (name(lo, hi) + ".split")
    if dst.exists():
        return [], pq.read_metadata(dst).num_rows
    if not mark.exists():
        for i in range(5):
            try:
                t = query(lo, hi)
                break
            except Exception as e:  # noqa: BLE001
                log(f"{name(lo, hi)}: {type(e).__name__} {str(e)[:150]}(やり直し {i + 1})")
                time.sleep(30 * (i + 1))
        else:
            raise IOError(f"{name(lo, hi)} が取れない")
        n = t.num_rows
        # 上限に当たった(行数が切りのよい数)なら分ける
        if n < MAXREC and not (n >= 500_000 and n % 1000 == 0):
            tmp = dst.with_suffix(".tmp")
            pq.write_table(t, tmp)
            tmp.replace(dst)
            return [], n
        mark.write_text(str(n))
        log(f"{name(lo, hi)}: {n:,} 行で上限 → 4 つに分ける")
    step = (hi - lo) // 4
    cuts = [lo + step * i for i in range(4)] + [hi]
    return [(cuts[i], cuts[i + 1]) for i in range(4)], 0


def main():
    workers = int(sys.argv[1]) if len(sys.argv) > 1 else 4
    OUT.mkdir(parents=True, exist_ok=True)
    step = SID_MAX // N_FIRST
    todo = [(step * i, step * (i + 1) if i < N_FIRST - 1 else SID_MAX) for i in range(N_FIRST)]
    t0 = time.time()
    done = rows = 0
    with cf.ThreadPoolExecutor(workers) as ex:
        fut = {ex.submit(work, lo, hi): (lo, hi) for lo, hi in todo}
        while fut:
            for f in cf.as_completed(list(fut)):
                fut.pop(f)
                kids, n = f.result()
                for lo, hi in kids:
                    fut[ex.submit(work, lo, hi)] = (lo, hi)
                if not kids:
                    done += 1
                    rows += n
                    if done % 16 == 0:
                        log(f"{done} 範囲・{rows:,} 行({time.time() - t0:.0f} 秒)")
                break
    log(f"終わり: {done} 範囲・{rows:,} 行({time.time() - t0:.0f} 秒)")


if __name__ == "__main__":
    main()
