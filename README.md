# fmode-report

Tiny reporter for permission bits. It parses an octal mode, prints the normalized
form, and can diff that mode against another one without touching the filesystem.

## Quick start

```console
$ cargo run --quiet -- 0755
mode   0755  rwxr-xr-x

$ cargo run --quiet -- 4755
mode   4755  rwsr-xr-x

$ cargo run --quiet -- 0755 --check 0644
mode   0755  rwxr-xr-x
diff   user.exec expected=set actual=clear
diff   group.exec expected=set actual=clear
diff   other.exec expected=set actual=clear
```

A clean comparison prints `check  ok` and exits 0:

```console
$ cargo run --quiet -- 0755 --check 755
mode   0755  rwxr-xr-x
check  ok
```

## How it works

- The spec is parsed as octal digits, with an optional `0o` prefix.
- Anything above `0o7777` is rejected; four digits is the hard ceiling.
- `normalized()` keeps the permission and special bits only.
- `--umask` clears permission bits but leaves setuid, setgid, and sticky alone.
- `--check` compares bit by bit and reports every mismatch, not just the first.

## Flags

| Flag | Argument | Meaning |
| --- | --- | --- |
| `--check` | mode | diff the normalized spec against this mode |
| `--umask` | mode | clear permission bits present in this mask |
| `--symbolic` | none | print only the nine character symbolic form |
| `-h`, `--help` | none | print usage and exit 2 |

Exit codes: `0` match, `1` mismatch, `2` bad arguments.

## Output format

`mode` lines carry the four digit octal form and the symbolic form. `diff` lines
name one bit at a time with `expected=` and `actual=` set to `set` or `clear`.

## Project layout

```
src/main.rs     argument parsing, exit codes
src/mode.rs     octal parsing, umask, symbolic rendering
src/report.rs   field-level diffing
```

## Development

```console
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

Unit tests live next to the code they cover.

## Limits

Only the classic twelve permission bits are modelled. There is no filesystem
access, no ACL support, and no plan to add either.
