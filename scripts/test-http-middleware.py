"""Exercise the post-receive body middleware through an independent source-free consumer."""
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
COMPILER = ROOT / 'target/debug/svr'
FLAGS = ['--experimental-generics', '--experimental-data']
TESTS = ['test_byte_boundaries', 'test_repeated_refusal_descriptor',
         'test_invalid_limits_and_fields', 'test_codec_errors',
         'test_explicit_short_circuit', 'test_type_exact_and_missing',
         'test_type_value_distinctions', 'test_type_duplicate_refusal',
         'test_type_errors', 'test_type_short_circuit',
         'test_json_media_variants', 'test_json_media_refusals', 'test_json_media_length_bounds', 'test_json_media_codec_error', 'test_json_media_short_circuit', 'test_composed_guard_order_and_immutability', 'test_composed_guard_errors']

with tempfile.TemporaryDirectory(prefix='svr-http-middleware-') as directory:
    root = Path(directory)
    app = root / 'tests/fixtures/http-middleware'
    library = root / 'stdlib/http-middleware'
    shutil.copytree(ROOT / 'tests/fixtures/http-middleware', app)
    shutil.copytree(ROOT / 'stdlib/http-middleware', library)
    shutil.copytree(ROOT / 'stdlib/http-server', root / 'stdlib/http-server')
    source = (app / 'main.svr').read_text()
    main = source.split('fn main() {', 1)[1]
    for name in TESTS:
        assert f'fn {name}()' in source and f'{name}();' in main, name
    tested = subprocess.run([str(COMPILER), 'test', *FLAGS, str(app)],
                            check=True, capture_output=True, text=True, timeout=30)
    expected = [f'PASS {name}' for name in TESTS] + [f'{len(TESTS)} passed; 0 failed; {len(TESTS)} total']
    assert tested.stdout.splitlines() == expected, tested.stdout
    print(tested.stdout, end='', flush=True)
    subprocess.run([str(COMPILER), 'run', *FLAGS, str(app)], check=True, timeout=30)
    executable = root / 'middleware'
    subprocess.run([str(COMPILER), 'build', *FLAGS, '--emit', 'exe', '--output',
                    str(executable), str(app)], check=True, timeout=600)
    shutil.rmtree(root / 'tests')
    shutil.rmtree(root / 'stdlib')
    subprocess.run([str(executable)], cwd=root, env={'PATH': '/nonexistent'},
                   check=True, timeout=30)
print('PASS post-receive body middleware: CLI/native, app and library sources removed, PATH cleared')
