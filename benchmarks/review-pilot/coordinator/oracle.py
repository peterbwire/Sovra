"""Coordinator-only behavioral oracle. Exclude from writer/reviewer workspaces.
Authored during setup; requires independent custodian review before a real study.
"""
import argparse
import json
import subprocess
import tempfile
from pathlib import Path


def snapshot(root):
    return {p.name: (p.read_bytes(), p.stat().st_mtime_ns) for p in root.iterdir()}


def evaluate(command):
    failures = []
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        file = root / "tasks.txt"
        cases = [
            ("missing", None, "completed 0\n", 0),
            ("empty", b"SVR-TASKS-2\n1\n", "completed 0\n", 0),
            ("mixed", b"SVR-TASKS-2\n5\n1|0|A\n2|1|B\n4|1|C\n", "completed 2\n", 0),
            ("all-open", b"SVR-TASKS-2\n2\n1|0|A\n", "completed 0\n", 0),
            ("all-done", b"SVR-TASKS-2\n3\n1|1|A\n2|1|B\n", "completed 2\n", 0),
            ("v1", b"SVR-TASKS-1\n3\n1|1|A\n0|0|\n2|0|B\n", "completed 1\n", 0),
            ("corrupt", b"SVR-TASKS-2\n2\n1|2|A\n", "error: invalid task file\n", 1),
            ("utf8", b"\xff", "error: load invalid_utf8\n", 1),
        ]
        for name, data, stdout, status in cases:
            if file.exists():
                file.unlink()
            if data is not None:
                file.write_bytes(data)
            (root / "tasks.txt.view").write_bytes(b"SVR-TASK-VIEW-1\nopen\nmissing")
            before = snapshot(root)
            for _ in range(2):
                try:
                    r = subprocess.run(command + ["completed-count", str(file)], capture_output=True, timeout=30)
                    if (r.returncode, r.stdout, r.stderr) != (status, stdout.encode(), b""):
                        failures.append(name + ": output/status")
                except (OSError, subprocess.TimeoutExpired):
                    failures.append(name + ": launch/timeout")
                    break
                after = snapshot(root)
                if before != after:
                    failures.append(name + ": persistence")
        for name, args in [("missing-path", []), ("extra-argument", [str(file), "extra"])]:
            before = snapshot(root)
            r = subprocess.run(command + ["completed-count"] + args, capture_output=True, timeout=30)
            if (r.returncode, r.stdout, r.stderr) != (1, b"error: expected completed-count <path>\n", b""):
                failures.append("arity")
            if snapshot(root) != before:
                failures.append(name + ": persistence")
        file.write_bytes(b"SVR-TASKS-2\n5\n1|0|Open\n4|1|Closed\n")
        before = snapshot(root)
        listed = subprocess.run(command + ["list", str(file)], capture_output=True, timeout=30)
        expected = b"tasks:\n1 | open | Open\n4 | done | Closed\ncount 2\n"
        if (listed.returncode, listed.stdout, listed.stderr) != (0, expected, b""):
            failures.append("list-mixed: output/status")
        if snapshot(root) != before:
            failures.append("list-mixed: persistence")
    return sorted(set(failures))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--command-json", required=True, help="Executable and fixed args as JSON array")
    options = parser.parse_args()
    failures = evaluate(json.loads(options.command_json))
    print(json.dumps({"behavior_pass": not failures, "failures": failures}, indent=2))
    raise SystemExit(bool(failures))
