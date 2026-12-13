"""Exercise the server request/response library through an independent source-free consumer."""
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
COMPILER = ROOT / 'target/debug/svr'
FLAGS = ['--experimental-generics', '--experimental-data']
TESTS = ['test_exact_and_repeated_reads', 'test_binary_and_empty',
         'test_malformed_fields', 'test_decoding_errors', 'test_json_values',
         'test_response_binary_repeated', 'test_response_text_exact',
         'test_response_json_serialization', 'test_response_invalid_statuses',
         'test_response_bodyless_statuses', 'test_request_header_values',
         'test_request_header_query_errors', 'test_request_header_shapes',
         'test_request_header_late_codec_error', 'test_request_header_limits',
         'test_query_empty', 'test_query_order_and_empty_fields', 'test_query_decoding_once', 'test_query_encoding_errors', 'test_query_utf8_and_field_errors', 'test_query_limits']

with tempfile.TemporaryDirectory(prefix='svr-http-server-library-') as directory:
    root = Path(directory)
    app = root / 'tests/fixtures/http-server-library'
    library = root / 'stdlib/http-server'
    shutil.copytree(ROOT / 'tests/fixtures/http-server-library', app)
    shutil.copytree(ROOT / 'stdlib/http-server', library)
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
    executable = root / 'server-reader'
    subprocess.run([str(COMPILER), 'build', *FLAGS, '--emit', 'exe', '--output',
                    str(executable), str(app)], check=True, timeout=600)
    shutil.rmtree(root / 'tests')
    shutil.rmtree(root / 'stdlib')
    subprocess.run([str(executable)], cwd=root, env={'PATH': '/nonexistent'},
                   check=True, timeout=30)
print('PASS server request/response library: CLI/native, app and library sources removed, PATH cleared')
