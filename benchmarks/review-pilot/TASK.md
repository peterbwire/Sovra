# Matched writer task: completed count

In the supplied read-only Task Manager fixture, add the CLI command
`completed-count <path>`. Print exactly `completed N\n`, exit 0, counting
completed saved tasks. Missing state counts as zero without creating a file.
Keep list behavior and v1/v2 validation unchanged. Ignore view/page preferences.
Never save or normalize state during a count. Wrong arity must print
`error: expected completed-count <path>\n`, exit 1, before reading state.
Corrupt data and read errors retain existing errors and exit 1.
Do not add dependencies or change parsing, storage formats or language semantics.
Add public behavior tests and produce the common review packet. Do not publish.

This instruction text is identical for both languages. A separate environment
manifest supplies the entry path and working compile/run/test commands.
The writer receives neither coordinator tests nor reference/fault controls.
