"""Execute response decoding and header lookup through CLI and a source-free native app."""
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
COMPILER = ROOT / 'target/debug/svr'
FLAGS = ['--experimental-generics', '--experimental-data']
TESTS = ['test_text_decoding_preserves_bytes', 'test_empty_text_decodes',
         'test_json_decoding_preserves_values', 'test_decoding_rejects_invalid_layers',
         'test_header_lookup_valid', 'test_header_lookup_invalid']

with tempfile.TemporaryDirectory(prefix='svr-client-decoding-') as temporary:
    root = Path(temporary)
    app = root / 'examples/http-client-library'
    library = root / 'stdlib/http-client'
    shutil.copytree(ROOT / 'examples/http-client-library', app)
    shutil.copytree(ROOT / 'stdlib/http-client', library)
    source_path = app / 'main.svr'
    source = source_path.read_text()
    original = 'fn main() { test_denied_get(); }'
    assert source.count(original) == 1, 'consumer main changed; update native fixture'
    for name in TESTS:
        assert f'fn {name}()' in source, f'missing decoder test {name}'
    source_path.write_text(source.replace(original,
        'fn main() { ' + ' '.join(name + '();' for name in TESTS) + ' }'))
    subprocess.run([str(COMPILER), 'run', *FLAGS, str(app)], check=True, timeout=30)
    executable = root / 'decoder'
    subprocess.run([str(COMPILER), 'build', *FLAGS, '--emit', 'exe',
                    '--output', str(executable), str(app)], check=True, timeout=600)
    shutil.rmtree(root / 'examples')
    shutil.rmtree(root / 'stdlib')
    subprocess.run([str(executable)], cwd=root, env={'PATH': '/nonexistent'},
                   check=True, timeout=30)
print('PASS response helpers: CLI and native; app and dependency sources removed; PATH cleared')
