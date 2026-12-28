# Proposed G14 TLS dependency probe

This isolated, pinned package is validation infrastructure, not a Sovra runtime
TLS implementation. The root toolchain now pins the same reviewed dependency closure; TLS host operations remain unimplemented. Its lock
and inventory retain the exact 30-crate candidate closure, including checksums,
manifest hashes and all files named as licenses in each published crate. Ring's
nested once_cell license files are included. License texts remain in upstream
sources and must pass the pinned inventory verification.

To reproduce, copy Cargo.toml, Cargo.lock and src into a temporary directory
outside the repository (avoiding the root Cargo source replacement), then run
`cargo vendor --locked /absolute/path/to/staged-vendor` there with network access.
From the repository, run:

```sh
python3 scripts/test-tls-dependency-probe.py /absolute/path/to/staged-vendor
```

The script requires Cargo/Rust 1.74.0, Node for integrity verification and ring's
platform C/assembly build tools. It copies the staged closure, checks every file
against the committed inventory, uses a fresh Cargo cache with offline resolution,
and runs the copied executable with empty PATH after deleting sources/build output.
It neither opens sockets nor installs a global crypto provider. The empty trust
store is intentional; no authenticated connection is demonstrated by this probe.

Rustls deprecates the ring provider because it lacks post-quantum algorithms.
The probe retains that warning; approval of this bounded classical TLS strategy
is not a post-quantum security claim. No blanket warning suppression is added.

Measured staged closure: 1,896 files, 110,233,477 bytes. Largest file is
`lib/libwindows.0.52.0.a` at 13,204,988 bytes. These are dependency-only values,
not full Sovra runtime payload totals. Windows/macOS execution, complete payload
bounds, current advisory review, handshake failures and certificate validation
remain separate gates. No native runtime dependency on Node or Rust is claimed
from anything beyond this small Linux provider executable.
