#!/usr/bin/env python3
"""Add pristine vendored sources omitted by Cargo's nested-package exclusion."""
import io
import os
from pathlib import Path, PurePosixPath
import tarfile
import tempfile
import tomllib


def complete(archive, vendor, prefix):
    archive, vendor = Path(archive), Path(vendor)
    additions = []
    if vendor.is_symlink() or not vendor.is_dir():
        raise ValueError('vendor directory required')
    for path in sorted(vendor.rglob('*')):
        if path.is_symlink() or not (path.is_file() or path.is_dir()):
            raise ValueError('vendor links/special files refused')
        if path.is_file():
            additions.append((f'{prefix}/vendor/{path.relative_to(vendor).as_posix()}', path))
    fd, temporary = tempfile.mkstemp(prefix='.svr-source-', dir=archive.parent)
    os.close(fd)
    try:
        with tarfile.open(archive, 'r:gz') as source, tarfile.open(temporary, 'w:gz') as output:
            seen = set()
            for member in source:
                parts = PurePosixPath(member.name).parts
                if (not parts or parts[0] != prefix or '..' in parts or '\\' in member.name
                        or member.name.startswith('/') or member.name in seen
                        or not (member.isfile() or member.isdir())):
                    raise ValueError('unsafe or duplicate source archive member')
                seen.add(member.name)
                if member.name.startswith(f'{prefix}/vendor/'):
                    raise ValueError('source archive already contains vendor entries')
                output.addfile(member, source.extractfile(member) if member.isfile() else None)
            for name, path in additions:
                data = path.read_bytes()
                member = tarfile.TarInfo(name)
                member.size, member.mode = len(data), 0o644
                output.addfile(member, io.BytesIO(data))
        os.replace(temporary, archive)
    finally:
        if os.path.exists(temporary):
            os.unlink(temporary)


if __name__ == '__main__':
    root = Path(__file__).resolve().parents[1]
    package = tomllib.loads((root / 'Cargo.toml').read_text())['package']
    prefix = f"{package['name']}-{package['version']}"
    complete(root / 'target/package' / f'{prefix}.crate', root / 'vendor', prefix)
    print('PASS source archive completed with vendored offline dependency closure')
