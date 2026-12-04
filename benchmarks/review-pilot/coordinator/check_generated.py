"""Deterministic generated valid-state checks against a construction-time count."""
import json
import random
import runpy
import subprocess
import sys
import tempfile
from pathlib import Path

from oracle import snapshot

ROOT = Path(__file__).resolve().parents[3]
SEED = 20261204
controls = runpy.run_path(str(Path(__file__).with_name("prepare_controls.py")))
rng = random.Random(SEED)
with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    fixture = root / "correct.py"
    fixture.write_text(controls["py_fixed"])
    javascript = root / "actual.cjs"
    compiler = str(ROOT / "target/debug/svr")
    app = str(ROOT / "dogfood/01-task-manager/main.svr")
    built = subprocess.run([compiler, "build", "--emit", "js", app],
                           capture_output=True, check=True, timeout=30)
    javascript.write_bytes(built.stdout)
    commands = {
        "sovra-interpreter": [compiler, "run", app, "--"],
        "sovra-javascript": ["node", str(javascript)],
        "python-fixture": [sys.executable, str(fixture)],
    }
    state = root / "state"
    state.mkdir()
    path = state / "tasks.txt"
    cases = []
    for index, size in enumerate([0, 1, 2, 3, 8, 25, 26, 50]):
        ids = rng.sample(range(1, 10000), size)
        flags = [rng.choice([False, True]) for _ in ids]
        titles = [f"Task {row} Café|猫😀" for row in range(size)]
        rows = "".join(f"{task_id}|{int(done)}|{title}\n"
                       for task_id, done, title in zip(ids, flags, titles))
        path.write_text(f"SVR-TASKS-2\n{max(ids, default=0) + 1}\n{rows}", encoding="utf-8")
        (state / "tasks.txt.view").write_text("SVR-TASK-VIEW-1\nopen\nabsent")
        (state / "tasks.txt.page").write_text("SVR-TASK-PAGE-1\n99\n")
        before = snapshot(state)
        expected = f"completed {sum(flags)}\n".encode()
        for backend, command in commands.items():
            for repeat in range(2):
                result = subprocess.run(command + ["completed-count", str(path)],
                                        capture_output=True, timeout=30)
                if (result.returncode, result.stdout, result.stderr) != (0, expected, b""):
                    raise AssertionError((index, backend, repeat, result))
                if snapshot(state) != before:
                    raise AssertionError((index, backend, "persistence"))
        cases.append({"size": size, "completed": sum(flags)})
report = {"seed": SEED, "cases": cases, "backends": list(commands),
          "repetitions": 2, "successful_executions": len(cases) * len(commands) * 2}
Path(__file__).with_name("generated-validation.json").write_text(json.dumps(report, indent=2) + "\n")
print(f"PASS {report['successful_executions']} generated-state executions")
