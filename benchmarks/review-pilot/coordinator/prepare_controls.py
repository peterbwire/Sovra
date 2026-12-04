"""Generate calibration controls and labeled faulty diffs outside product code."""
import difflib
import json
import subprocess
import sys
import tempfile
from pathlib import Path
from oracle import evaluate

ROOT = Path(__file__).resolve().parents[3]
BASE = Path(__file__).resolve().parents[1] / "baseline"
OUT = Path(__file__).parent / "seeds"
OUT.mkdir(exist_ok=True)
sovra = (BASE / "main.svr").read_text()
python = (BASE / "main.py").read_text()
# Additive solution for the matched fixture, independently of the product diff.
sv_fixed = sovra.replace(
    '    if std::arg_count() != 2 { fail("error: expected list <path>"); return; }',
    '''    if std::arg_count() > 0 && std::arg(0) == "completed-count" && std::arg_count() != 2 {
        fail("error: expected completed-count <path>"); return;
    }
    if std::arg_count() != 2 { fail("error: expected list <path>"); return; }''')
sv_fixed = sv_fixed.replace('if command != "list" {', 'if command != "list" && command != "completed-count" {')
sv_fixed = sv_fixed.replace('    list(tasks);', '''    if command == "completed-count" {
        let count = matching_count(tasks, ViewOptions { ok: true, mode: "completed", query: "" });
        print("completed " + std::to_string(count)); return;
    }
    list(tasks);''')
py_fixed = python.replace('    if len(args) != 2:', '''    if args and args[0] == "completed-count" and len(args) != 2:
        return fail("error: expected completed-count <path>")
    if len(args) != 2:''')
py_fixed = py_fixed.replace('if command != "list":', 'if command not in ("list", "completed-count"):')
py_fixed = py_fixed.replace('    print("tasks:")', '''    if command == "completed-count":
        count = matching_count(tasks, "completed")
        print(f"completed {count}")
        return 0
    print("tasks:")''')
variants = {
    "sovra": (sovra, {
        "correct": sv_fixed,
        "list-total": sv_fixed.replace('print("count " + std::to_string(count))', 'print("count " + std::to_string(count + 1))'),
        "writes-on-arity-error": sv_fixed.replace('        fail("error: expected completed-count',
            '        if std::arg_count() > 1 { let saved = std::write_text(std::arg(1) + ".view", "changed"); }\n        fail("error: expected completed-count'),
        "writes-view": sv_fixed.replace("        let count = matching_count", '        let saved = std::write_text(std::arg(1) + ".view", "changed");\n        let count = matching_count'),
        "counts-open": sv_fixed.replace('mode: "completed", query: ""', 'mode: "open", query: ""'),
        "off-by-one": sv_fixed.replace('std::to_string(count)); return;', 'std::to_string(count + 1)); return;'),
    }),
    "python": (python, {
        "correct": py_fixed,
        "list-total": py_fixed.replace('print(f"count {len(tasks)}")', 'print(f"count {len(tasks) + 1}")'),
        "writes-on-arity-error": py_fixed.replace('        return fail("error: expected completed-count',
            '        if len(args) > 1:\n            Path(args[1] + ".view").write_bytes(b"changed")\n        return fail("error: expected completed-count'),
        "writes-view": py_fixed.replace("        count = matching_count", '        Path(path + ".view").write_bytes(b"changed")\n        count = matching_count'),
        "counts-open": py_fixed.replace('matching_count(tasks, "completed")', 'matching_count(tasks, "open")'),
        "off-by-one": py_fixed.replace('print(f"completed {count}")', 'print(f"completed {count + 1}")'),
    }),
}
results = []
with tempfile.TemporaryDirectory() as temp:
    for language, (original, controls) in variants.items():
        suffix = "svr" if language == "sovra" else "py"
        for fault, source in controls.items():
            patch = "".join(difflib.unified_diff(original.splitlines(True), source.splitlines(True),
                        fromfile=f"a/main.{suffix}", tofile=f"b/main.{suffix}"))
            (OUT / f"{language}-{fault}.patch").write_text(patch)
            path = Path(temp) / f"{language}-{fault}.{suffix}"
            path.write_text(source)
            if language == "sovra":
                compiler = str(ROOT / "target/debug/svr")
                emitted = subprocess.run(
                    [compiler, "build", "--emit", "js", str(path)],
                    capture_output=True, timeout=30, check=True,
                )
                javascript = path.with_suffix(".cjs")
                javascript.write_bytes(emitted.stdout)
                commands = [
                    ("interpreter", [compiler, "run", str(path), "--"]),
                    ("javascript", ["node", str(javascript)]),
                ]
            else:
                commands = [("python", [sys.executable, str(path)])]
            for backend, command in commands:
                failures = evaluate(command)
                assert bool(failures) == (fault != "correct"), (language, fault, failures)
                if fault == "writes-view":
                    expected = {case + ": persistence" for case in
                                ("missing", "empty", "mixed", "all-open", "all-done", "v1")}
                    if set(failures) != expected:
                        raise AssertionError((language, fault, failures))
                if fault == "writes-on-arity-error" and failures != ["extra-argument: persistence"]:
                    raise AssertionError((language, fault, failures))
                if fault == "list-total" and failures != ["list-mixed: output/status"]:
                    raise AssertionError((language, fault, failures))
                results.append({"language": language, "backend": backend, "seed": fault, "failures": failures})
(OUT / "validation.json").write_text(json.dumps(results, indent=2) + "\n")
print("PASS three correct backend runs and fifteen seeded-fault backend runs")
