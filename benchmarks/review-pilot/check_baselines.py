"""Public parity gate for the paired read-only fixture; no human measurements."""
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BASE = Path(__file__).parent / "baseline"
commands = [
    [str(ROOT / "target/debug/svr"), "run", str(BASE / "main.svr"), "--"],
    [sys.executable, str(BASE / "main.py")],
]
cases = [
    (None, 0, "tasks:\ncount 0\n"),
    (b"SVR-TASKS-2\n1\n", 0, "tasks:\ncount 0\n"),
    ("SVR-TASKS-2\n4\n1|0|Open\n3|1|Café|猫\n".encode(), 0,
     "tasks:\n1 | open | Open\n3 | done | Café|猫\ncount 2\n"),
    (b"SVR-TASKS-1\n2\n0|0|\n1|1|Old\n0|0|\n", 0, "tasks:\n1 | done | Old\ncount 1\n"),
    (b"SVR-TASKS-2\n2\n1|0|A\x1bB\n", 0, "tasks:\n1 | open | A\\u{001B}B\ncount 1\n"),
    (b"SVR-TASKS-2\n3\n1|0|A\n1|1|B\n", 1, "error: invalid task file\n"),
    (b"SVR-TASKS-2\n2\n1|2|A\n", 1, "error: invalid task file\n"),
    (b"SVR-TASKS-2\n2\n1|0|A", 1, "error: invalid task file\n"),
    (b"SVR-TASKS-2\n01\n", 1, "error: invalid task file\n"),
    (b"\xff", 1, "error: load invalid_utf8\n"),
]
with tempfile.TemporaryDirectory() as temp:
    for index, (data, status, output) in enumerate(cases):
        path = Path(temp) / str(index)
        if data is not None:
            path.write_bytes(data)
        for command in commands:
            result = subprocess.run(command + ["list", str(path)], capture_output=True, timeout=30)
            assert (result.returncode, result.stdout.decode(), result.stderr) == (status, output, b""), result
            assert path.exists() == (data is not None)
            if data is not None:
                assert path.read_bytes() == data
print(f"PASS {len(cases)} baseline cases per language (read-only scope)")
