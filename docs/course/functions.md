# Functions and local inference

Status: Implemented for the current executable subset, following approved
[G08 implementation contract](../design/G08_IMPLEMENTATION_CONTRACTS.md#0002-function-typing). Run
`cargo run -- run examples/functions/main.svr` to print `5`.

Every function parameter needs an explicit type. A local `let` binding can
infer its type from its initializer:

```svr
fn length(value: String) -> Int {
    let count = std::len(value)
    return count
}

fn main() {
    let text = "Sovra"
    let count = length(text)
    print(count)
}
```

`value: String` tells callers what `length` accepts. `-> Int` states what it
returns. `std::len` returns the number of UTF-8 bytes in a string, so `count`
is inferred as `Int`. The inferred type of `text` is `String`. The bare `print`
call remains a compatibility alias for `std::print`.

These primitive types are available: `Unit`, `Bool`, `Int`, `Float`, `String`.
Explicit annotations preserve numeric widening: an Int argument can be passed
to a Float parameter. A value of another incompatible type is rejected; for
example, `length(5)` produces `E3007` because `length` expects a String.

## Missing annotations

This declaration is invalid even when nobody calls it:

```svr
fn length(value) -> Int {
    return std::len(value)
}
```

Source checking reports `E3014` at the name `value`:

```text
parameter `value` requires an explicit type annotation; write `value: Type`
```

Replace the placeholder `Type` with the intended type; here, write
`value: String`. The compiler does not infer function parameter types from
their bodies or callers. This rule also applies to unused parameters, exported
module functions and non-exported module functions. It is a compatibility
change for older Sovra code that omitted parameter annotations.

## Return types

Omitting a return annotation means `Unit`. It does not infer a return type.
For example, `fn main()` has a Unit return type and may end without `return`.
An explicit alias to `Unit` is also valid for `main`. Aliases do not bypass the
entry rule: `type Result = Int; fn main() -> Result { return 1; }` produces
`E3010`, as does a record return type. Other functions may return those types.
A function declared `-> Int` must use an explicit return statement; an
expression at the end of the body does not implicitly return its value.
Returning a value of an incompatible type produces `E3002`; a non-Unit function
that falls through produces `E3013` in the current straight-line grammar.

## Check the source file

```text
cargo run -- check examples/functions/main.svr
cargo run -- run examples/functions/main.svr
cargo run -- build --emit js examples/functions/main.svr
```

Source `check`, `run` and `build` all apply these semantic rules. Project
directory checking remains a manifest and wiring scan; its success does not
validate function annotations or bodies. Aliases and records are available in
the executable language; see [Records and named types](records.md).

`Unit`, `Bool`, `Int`, `Float`, `String`, and declared alias/struct names are
valid annotation names. An unknown name such as `Strng`, `Text` or `Any`
produces E3017 in a parameter, return type or local binding, pointing to the
type name itself. JSON reports retain that exact token's byte range and
line/column. These rules apply to executable source checks, not Fielddesk's
project wiring scan.

The interpreter and JavaScript backend limit simultaneously active user-function
calls to 256, counting `main`. Builtins do not add a frame. Recursive calls beyond
that boundary report a call-depth error; sequential calls release their frames
as they return.

Source nesting has a separate compiler limit: 128 open parentheses and an
expression tree at most 128 nodes deep. Excess depth reports E2007 rather than
crashing. A chain of 127 nested calls is at the expression-tree boundary because
the innermost value also counts as one level. Split deeply nested calculations
into sequential `let` bindings; adding more shallow statements does not consume
nesting depth. Application inspection separately limits block nesting to 128.
Nested `else if` chains share the statement-depth budget with `if`/`while`
blocks, even when the source has few open braces. A function can contain 127
nested control statements; the next level produces E2007 before constructing
an excessive recursive tree.

Function values are not implemented. `let value = std::len` produces E3015;
`let value = std::len("hello")` calls the function and infers an Int result.
The same restriction applies to exported module functions used without a call.

Declaring a top-level `fn print` produces E3016 because `print` is the builtin
compatibility alias. Rename the user function; calling `print(value)` remains
supported. Exact exported builtin collisions follow the same rule under
[G08 implementation contract](../design/G08_IMPLEMENTATION_CONTRACTS.md#0003-builtin-name-collisions).

When a source contains unexpected tokens between declarations, the parser skips
that invalid run and resumes at the next declaration. Fix the first reported
syntax error before interpreting later errors; recovery never makes invalid code
executable. JSON reports keep the original ranges of the errors that remain.

Recovery inside nested `if`/`else` and `while` blocks keeps checking subsequent
statements in that block. A malformed initializer does not consume a following
`let`, `return`, `if` or `while` statement. This helps report independent syntax
errors together; all syntax errors must still be fixed before execution.

An indexed expression such as `items[0]` may be a read or the target of an
assignment. If its index syntax is malformed, the parser reports that fault
without repeating it during assignment detection. Add the missing expression
or closing `]`, then check again.
