#!/usr/bin/env python3
"""Validate the proposed TLS closure and build an isolated offline provider probe."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

root = Path(__file__).resolve().parent.parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('vendor', type=Path, help='Cargo-vendored proposed TLS closure')
parser.add_argument('--toolchain', default='1.74.0')
args = parser.parse_args()
cargo = shutil.which('cargo')
node = shutil.which('node')
if not cargo or not node:
    raise SystemExit('cargo and node are required for this build-time probe')
with tempfile.TemporaryDirectory(prefix='sovra-tls-offline-') as temp:
    work = Path(temp)
    shutil.copytree(root / 'toolchain/tls-probe', work, dirs_exist_ok=True)
    source = args.vendor.resolve()
    if any(path.is_symlink() for path in source.rglob('*')):
        raise SystemExit('vendor links refused')
    shutil.copytree(source, work / 'vendor', symlinks=True)
    inventory = json.loads((work / 'third-party.json').read_text())
    notices = ('Sovra third-party notices\nPinned dependency license texts are reproduced below.\n'
               'Conditional platform dependencies may not be linked in every executable.\n\n')
    for package in inventory:
        notices += f"===== {package['name']} {package['version']} =====\n{package['source']}\n\n"
        notices += '\n\n'.join(f'--- {name} ---\n' +
            (work / 'vendor' / package['directory'] / name).read_text().rstrip()
            for name in package['license_files']) + '\n\n'
    (work / 'THIRD_PARTY_NOTICES.txt').write_text(notices)
    subprocess.run([node, str(root / 'scripts/verify-vendored-dependencies.mjs'), str(work)], check=True)
    (work / '.cargo').mkdir()
    (work / '.cargo/config.toml').write_text(
        '[source.crates-io]\nreplace-with = "vendored-sources"\n'
        '[source.vendored-sources]\ndirectory = "vendor"\n')
    env = dict(os.environ, CARGO_HOME=str(work / 'empty-cargo-home'), CARGO_NET_OFFLINE='true')
    env.pop('CARGO_TARGET_DIR', None)
    subprocess.run([cargo, '+' + args.toolchain, 'build', '--offline', '--locked'], cwd=work, env=env, check=True)
    executable = work / 'target/debug' / ('sovra.exe' if os.name == 'nt' else 'sovra')
    standalone = work / executable.name
    shutil.copyfile(executable, standalone)
    standalone.chmod(0o755)
    for directory in ['src', 'vendor', 'target', 'empty-cargo-home', '.cargo']:
        shutil.rmtree(work / directory, ignore_errors=True)
    subprocess.run([str(standalone)], cwd=work, env=dict(os.environ, PATH=''), check=True)
    print('PASS offline TLS closure, fresh Cargo cache, relocated provider executable without build sources or PATH tools')
