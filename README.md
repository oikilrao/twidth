# twidth

Report the width available to a terminal command and wrap text to fit it.
Detection looks at `TWIDTH_COLUMNS` first, then at `--width`, then at
`--fallback`, so the same binary works in an interactive shell and in a pipe.

```
$ printf 'the quick brown fox jumps over the lazy dog\n' | cargo run --quiet -- --fallback 24
the quick brown fox
jumps over the lazy
dog
```

## How it works

1. `--width` wins when it is present; no detection runs.
2. Otherwise `TWIDTH_COLUMNS` is parsed as a positive integer.
3. Otherwise `--fallback` is used, defaulting to 80.

Text arrives from the first positional argument or from stdin. Each paragraph
is reflowed on word boundaries, blank lines are preserved, and a word wider
than the target is split rather than allowed to overflow. Widths below 8
columns are rejected because a line that narrow cannot hold a word plus the
separator the wrapper needs.

## Options

| Flag | Default | Meaning |
| --- | --- | --- |
| `-f`, `--fallback N` | `80` | Width used when the environment has none |
| `-w`, `--width N` | none | Skip detection and use N columns |
| `-p`, `--print-source` | off | Report the winning source on stderr |
| `-h`, `--help` | off | Print usage and exit 0 |

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Width resolved and every line written |
| `2` | Bad flag, bad width, or unreadable input |

```
$ twidth --width 0
twidth: width must be greater than zero
$ echo $?
2
```

## Project layout

```
src/main.rs    flag parsing and the CLI loop
src/detect.rs  width resolution and provenance
src/wrap.rs    word wrapping
src/error.rs   shared error enum
```

## Development and tests

```
cargo check --all-targets
cargo test
```

Unit tests live beside the modules they cover; they assert wrapping at exact
boundaries, splitting of long words, and the rejection paths for zero and
too-narrow widths.

## Limits

No terminal ioctl is issued, so a pipe without `TWIDTH_COLUMNS` always lands on
the fallback. Tabs and ANSI escape sequences are measured as ordinary
characters.
