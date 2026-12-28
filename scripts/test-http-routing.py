"""Run the exact-routing consumer through CLI and source-free native execution."""
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
COMPILER = ROOT / 'target/debug/svr'
FLAGS = ['--experimental-generics', '--experimental-data']
TESTS = ['test_exact_dispatch', 'test_empty_table', 'test_generic_payload',
         'test_invalid_tables', 'test_table_boundaries']

with tempfile.TemporaryDirectory(prefix='svr-http-routing-') as directory:
    root = Path(directory)
    app = root / 'examples/http-routing'
    library = root / 'stdlib/http-routing'
    shutil.copytree(ROOT / 'examples/http-routing', app)
    shutil.copytree(ROOT / 'stdlib/http-routing', library)
    source = (app / 'main.svr').read_text()
    main = source.split('fn main() {', 1)[1]
    for name in TESTS:
        assert f'fn {name}()' in source and f'{name}();' in main, name
    subprocess.run([str(COMPILER), 'run', *FLAGS, str(app)], check=True, timeout=30)
    executable = root / 'routing'
    subprocess.run([str(COMPILER), 'build', *FLAGS, '--emit', 'exe', '--output',
                    str(executable), str(app)], check=True, timeout=600)
    shutil.rmtree(root / 'examples')
    shutil.rmtree(root / 'stdlib')
    subprocess.run([str(executable)], cwd=root, env={'PATH': '/nonexistent'},
                   check=True, timeout=30)
print('PASS exact routing: CLI/native, app and library sources removed, PATH cleared')
