"""配布ファイルを <GAIA_DR4_ROOT>/raw/<名前>/ へ丸ごと取る。書きながら MD5 を計算して公式の値と比べる。途中から再開できる。
  python download.py <名前> <配布元のフォルダー URL> <MD5 の一覧> [並列数]
MD5 の一覧は「md5  ./相対パス」の形(Gaia の _MD5SUM.txt)。合ったファイルは <名前>\\_verified.txt に 1 行ずつ書く。"""
import concurrent.futures as cf
import hashlib
import sys
import threading
import time
import os
import urllib.request
from pathlib import Path

from common import RAW as ROOT
CHUNK = 4 << 20


def fetch(url, dst, md5_want, retries=5):
    part = dst.with_name(dst.name + ".part")
    last = None
    for i in range(retries):
        try:
            h = hashlib.md5()
            n = 0
            with urllib.request.urlopen(url, timeout=120) as r, open(part, "wb") as f:
                while True:
                    b = r.read(CHUNK)
                    if not b:
                        break
                    h.update(b)
                    f.write(b)
                    n += len(b)
            if h.hexdigest() != md5_want:
                raise IOError(f"MD5 が違う: {h.hexdigest()} != {md5_want}")
            part.replace(dst)
            return n
        except Exception as e:  # noqa: BLE001
            last = e
            time.sleep(5 * (i + 1))
    raise last


def main():
    name, base, md5file = sys.argv[1], sys.argv[2].rstrip("/") + "/", Path(sys.argv[3])
    workers = int(sys.argv[4]) if len(sys.argv) > 4 else 8
    out = ROOT / name
    out.mkdir(parents=True, exist_ok=True)
    # 同じ名前で 2 つ同時に実行すると _verified.txt への書き足しが混ざって行が抜ける(UCAC4 で 20 行抜けた)ので止める
    lock = out / "_lock"
    try:
        os.close(os.open(lock, os.O_CREAT | os.O_EXCL))
    except FileExistsError:
        sys.exit(f"{lock} があります。同じ名前の download.py が動いていないことを確かめてから消してください。")
    try:
        run(name, base, md5file, workers, out)
    finally:
        lock.unlink(missing_ok=True)


def run(name, base, md5file, workers, out):
    ver_path = out / "_verified.txt"
    verified = set(ver_path.read_text(encoding="utf-8").split()) if ver_path.exists() else set()
    items = []
    for line in md5file.read_text(encoding="utf-8").splitlines():
        parts = line.split()
        if len(parts) != 2 or line.startswith("#"):
            continue
        md5, rel = parts[0], parts[1].lstrip("*").removeprefix("./")
        if rel in verified:
            continue
        items.append((md5, rel))
    log = open(out / "_download.log", "a", encoding="utf-8")
    tlock = threading.Lock()
    t0 = time.time()
    total = [0, 0, 0]  # バイト、本数、失敗

    def one(md5, rel):
        dst = out / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        n = fetch(base + rel, dst, md5)
        with tlock:
            total[0] += n
            total[1] += 1
            with open(ver_path, "a", encoding="utf-8") as v:
                v.write(rel + "\n")
            el = time.time() - t0
            log.write(f"{time.strftime('%H:%M:%S')} {total[1]}/{len(items)} {rel} {n / 1e6:.1f} MB / "
                      f"累計 {total[0] / 1e9:.2f} GB {total[0] / el / 1e6:.1f} MB/秒\n")
            log.flush()

    with cf.ThreadPoolExecutor(workers) as ex:
        futs = {ex.submit(one, m, r): r for m, r in items}
        for fu in cf.as_completed(futs):
            try:
                fu.result()
            except Exception as e:  # noqa: BLE001
                with tlock:
                    total[2] += 1
                    log.write(f"{time.strftime('%H:%M:%S')} 失敗 {futs[fu]}: {type(e).__name__}: {e}\n")
                    log.flush()
    msg = f"{name}: {total[1]} 本 {total[0] / 1e9:.2f} GB、失敗 {total[2]}、{time.time() - t0:.0f} 秒"
    log.write(msg + "\n")
    print(msg)


if __name__ == "__main__":
    main()
