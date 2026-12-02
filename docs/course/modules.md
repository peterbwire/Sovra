# Inline modules and function validation

A module groups functions in one source file. Mark a function `export` and call
it as `module::function`. Run the checked-in example:

```text
cargo run -- run examples/modules/main.svr
```

It prints `42`. In [the example](../../examples/modules/main.svr), `math::double`
calls `math::add`. The qualified spelling is required even inside `math`.
Top-level functions remain callable by bare name, and builtins use `std::`.
This is inline grouping, not cross-file imports.

Modules also own their record and alias names. `fractional::Point` and
`whole::Point` can coexist and are different nominal types, even if their fields
match. Inside each module, bare `Point` resolves to that module's declaration;
it does not leak into the root or sibling modules. A root declaration remains
available where no module-local declaration shadows it. Qualified same-file
record/alias access retains its existing behavior; package consumers additionally
require `export struct` and an explicit dependency import.

Run [the scoped-type example](../../examples/scoped-types/main.svr):

```text
cargo run -- run examples/scoped-types/main.svr
```

It prints `1.5`, `1.5`, `1`, and `root`. Two modules independently use the names
`Point` and `Scalar`, while a third `Point` lives at the root. Float aliases and
inferred field types preserve numeric widening in both execution engines.
Code that previously relied on a module type leaking into global bare-name
lookup must use its qualified spelling. Duplicate declarations within one scope
still fail with E3008; unresolved names and alias cycles fail with E3017.

Function names must be unique within a module, including private/exported
combinations. A repeated name produces E3008 at the repeated declaration.
Exported names must also avoid exact builtin collisions: exporting `std::len`
produces E3016, while `std::extra` or `other::len` are allowed. Private module
functions also obey this collision check under G12 implementation contract.

Every function body is checked, including unused and non-exported module
functions. For example, this is invalid:

```svr
mod math {
    export fn answer() -> Int {
        return missing
    }
}
fn main() {}
```

`svr check`, `svr run`, and `svr build` reject this source with `E3001` for the
undefined variable. Wrong return/local types, invalid calls and operators, and
duplicate parameter names are also checked. Parameters and locals belong only
to their function.

A function annotated with a non-Unit return type needs an explicit `return`.
For example, `fn answer() -> Int { 42 }` fails with `E3013`; write
`fn answer() -> Int { return 42 }`. Unit functions can finish without `return`.

Only top-level `main` is the entry point and must take no parameters and return
`Unit`. An exported `math::main(value: Int) -> Int` is an ordinary function.
Private functions are callable from their own module using qualified names,
such as `math::add`; external calls receive E3004. They are emitted into IR.
Privacy is enforced by source checking, not by hiding generated symbols.
Bare names still refer to top-level functions or builtins. Recursion uses the
existing 256-frame limit. General source-file loading remains planned. Local dependency packages are executable
through the [local-package linker](local-packages.md); directories without dependencies
retain separate, partial application
scanner; they do not provide these source-file semantic guarantees.
