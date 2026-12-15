"""表を作る処理で共通に使う置き場所と定数。
置き場所は環境変数 GAIA_DR4_ROOT(無ければカレントフォルダーの gaia-dr4)。その下に raw・work・out を作る。"""
import os
from pathlib import Path

ROOT = Path(os.environ.get("GAIA_DR4_ROOT") or "gaia-dr4").resolve()
RAW = ROOT / "raw"
WORK = ROOT / "work"
OUT = ROOT / "out"

GAIA_EPOCH = 2017.5          # DR4 の位置の元期(全天体)
G_CAND = 17.0                # UCAC4 とクロスマッチする相手(この等級より明るい DR4 の星)
G_MAX = 16.0                 # 表に入れる等級の上限
ZONE_DEG = 0.2               # UCAC4 のゾーン幅。クロスマッチの区分けにも使う
N_ZONE = 900


def posix(p):
    """duckdb に渡すパス(/ 区切り)。"""
    return str(p).replace("\\", "/")


def duck(threads=16, mem="48GB"):
    import duckdb
    con = duckdb.connect()
    con.execute(f"SET threads={threads}")
    con.execute(f"SET memory_limit='{mem}'")
    tmp = WORK / "duckdb_tmp"
    tmp.mkdir(parents=True, exist_ok=True)
    con.execute(f"SET temp_directory='{posix(tmp)}'")
    con.execute("SET preserve_insertion_order=false")
    return con
