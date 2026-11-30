#!/usr/bin/env python3
import importlib.util
import io
from pathlib import Path
import tarfile
import tempfile
spec = importlib.util.spec_from_file_location('source_vendor', Path(__file__).with_name('complete-source-package.py'))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
with tempfile.TemporaryDirectory() as temporary:
    root = Path(temporary)
    vendor = root / 'vendor';vendor.mkdir();(vendor / 'source.rs').write_bytes(b'pristine\n')
    archive = root / 'test.crate'
    def write(name, link=False):
        with tarfile.open(archive, 'w:gz') as out:
            member = tarfile.TarInfo(name)
            if link: member.type, member.linkname = tarfile.SYMTYPE, '/tmp/outside'
            else: member.size = 4
            out.addfile(member, None if link else io.BytesIO(b'base'))
    write('pkg-1/Cargo.toml')
    module.complete(archive,vendor,'pkg-1')
    with tarfile.open(archive,'r:gz') as result:
        assert result.extractfile('pkg-1/Cargo.toml').read()==b'base'
        assert result.extractfile('pkg-1/vendor/source.rs').read()==b'pristine\n'
    for name,link in [('pkg-1/vendor/existing',False),('pkg-1/../escape',False),('pkg-1/link',True)]:
        write(name,link);before=archive.read_bytes()
        try: module.complete(archive,vendor,'pkg-1')
        except ValueError: pass
        else: raise AssertionError('unsafe archive accepted')
        assert archive.read_bytes()==before
    assert not list(root.glob('.svr-source-*'))
print('PASS source vendor archive: byte preservation, duplicate vendor, traversal, links and atomic refusal')
