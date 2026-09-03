# weifmt

`weifmt` turns integer wei values into decimal ether strings. It never uses floating point, so values stay exact even when the amount is very large. The CLI is small on purpose: pass one or more wei values, or read them line by line from stdin.

## Quick start

```sh
cargo run -- 1234500000000000000
```

```text
1.2345
```

The binary is named `weifmt`:

```sh
cargo build --release
./target/release/weifmt 1000000000000000000
```

## Options

| Flag | Meaning | Default |
| --- | --- | --- |
| `-d, --decimals <N>` | Number of decimal places in the output, from 0 to 38. | `18` |
| `--pad` | Keep trailing zeroes instead of trimming them. | off |
| `-s, --suffix <TXT>` | Add a space and this text after every result. | empty |
| `--stdin` | Read one wei value per line from standard input. | off |
| `-h, --help` | Print usage information. | |
| `-V, --version` | Print the program version. | |

Positional values and `--stdin` cannot be combined in one run. Blank stdin lines are skipped.

## Examples

Trimmed output is the default:

```sh
$ weifmt 1234500000000000000
1.2345
```

Use `--pad` when you want a fixed-width fraction:

```sh
$ weifmt --pad 1234500000000000000
1.234500000000000000
```

Batch input keeps the same exact parsing rules:

```sh
$ printf '1\n1000000000000000000\n500000000000000000\n' | weifmt --stdin
0.000000000000000001
1
0.5
```

Add a label when another tool expects one:

```sh
$ weifmt --suffix ETH 2500000000000000000
2.5 ETH
```

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Every value was formatted successfully. |
| `1` | A value could not be parsed, or stdin could not be read. |
| `2` | The command line was invalid. |

## Tests

```sh
cargo test
```

The test suite covers parsing limits, trailing-zero trimming, padded output, and invalid decimals.
