# ansi-strip-cli

Remove ANSI terminal control sequences from captured logs, preserve the readable text, and count each escape sequence class with a small Rust state machine.

## Quick start

cargo run --quiet -- /var/log/deploy.log

Input with color and a progress control sequence:

```
ESC[32mok ESC[0m build finished
```

Output:

```
ok build finished
```

To inspect sequence counts on stderr:

cargo run --quiet -- --counts /var/log/deploy.log

The counts map is sorted by class label before it is printed.

## How it works

The scanner walks the input as bytes. A byte equal to ESC starts one sequence; every other byte is copied to the output buffer. Escape parsing recognizes these classes:

- CSI sequences, such as SGR color changes, and records the final byte as `CSI:m`.
- OSC strings terminated by BEL or ESC backslash.
- DCS, APC, and PM strings terminated by ESC backslash.
- Charset and designator escapes, including two-byte forms.
- Lone or unrecognized ESC bytes, recorded as `ESC:lone`, `ESC:byte`, or `ESC:<char>`.

The parser consumes an incomplete sequence to end of input and labels it as incomplete. Because all removed bytes are ASCII control bytes, the remaining UTF-8 text stays valid.

## Options

| Flag | Meaning |
| --- | --- |
| `-o, --output PATH` | Write stripped text to PATH instead of stdout. |
| `-c, --counts` | Print total and per-class counts to stderr. |
| `--fail-on-sequences` | Exit 1 when at least one sequence is removed. |
| `-h, --help` | Show command help. |

The input path `-` reads from standard input.

## Output and exit codes

Stripped text goes to stdout unless `--output` is set. Counts are diagnostic output and never mix with the stripped text. Exit code 0 means success, 1 means `--fail-on-sequences` found a sequence, and 2 means argument or I/O failure.

## Project layout

- `src/lib.rs` contains the scanner and the `StripReport` type.
- `src/main.rs` handles arguments, file input, output, and counts.
- `tests/strip.rs` covers CSI, OSC, incomplete, charset, and UTF-8 cases.
- `Cargo.toml` declares no external dependencies.

## Development and tests

cargo test

cargo clippy --all-targets -- -D warnings

The implementation uses only the Rust standard library. The binary is named `ansistrip`; the library target is named `ansistrip` as well.

## Limitations and license

The scanner targets terminal escape syntax rather than every control byte in the C0 range. Other control characters are preserved. Sequence counts describe syntactic classes, not semantic effects. Released under the MIT license; see `LICENSE`.
