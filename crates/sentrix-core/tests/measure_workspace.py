"""Local SQLite query microbenchmark. No user database or network access."""
import platform
import sqlite3
import statistics
import tempfile
import time
from pathlib import Path

MIGRATIONS = Path(__file__).resolve().parents[3] / "migrations"
QUERY = "SELECT payload FROM records ORDER BY created DESC LIMIT 1000"


def measure(conn):
    plan = conn.execute("EXPLAIN QUERY PLAN " + QUERY).fetchall()
    expected = conn.execute(QUERY).fetchall()
    assert len(expected) == 1000
    results = []
    for _ in range(5):
        start = time.perf_counter_ns()
        rows = conn.execute(QUERY).fetchall()
        results.append((time.perf_counter_ns() - start) / 1e6)
        assert rows == expected
    print(plan, "ms", [round(t, 3) for t in results], "median", round(statistics.median(results), 3), flush=True)
    return expected


def run(n):
    with tempfile.TemporaryDirectory() as folder:
        conn = sqlite3.connect(Path(folder) / "bench.sqlite", cached_statements=0)
        try:
            conn.execute("PRAGMA journal_mode=WAL")
            for script in sorted(MIGRATIONS.glob("000[123]_*.sql")):
                conn.executescript(script.read_text(encoding="utf-8"))
            conn.execute(
                """WITH RECURSIVE seq(i) AS (
                       SELECT 1 UNION ALL SELECT i+1 FROM seq WHERE i < ?
                   ) INSERT INTO records
                   SELECT printf('%016x',i),json_object('id',i,'bytes',512),
                          strftime('%Y-%m-%dT%H:%M:%SZ',1600000000+i,'unixepoch') FROM seq""",
                (n,),
            )
            conn.commit()
            print(n, "v3", flush=True)
            before = measure(conn)
            conn.executescript((MIGRATIONS / "0004_workspace_indexes.sql").read_text(encoding="utf-8"))
            print(n, "v4", flush=True)
            after = measure(conn)
            assert before == after
        finally:
            conn.close()


if __name__ == "__main__":
    print(platform.platform(), platform.python_version(), "SQLite", sqlite3.sqlite_version)
    for size in [10_000, 100_000, 500_000, 1_000_000]:
        run(size)
