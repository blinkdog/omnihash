# omnihash
Every hash on every core all at once

omnihash is a command-line tool for hashing the same input with multiple
algorithms in one pass. It reads the data once, fans each chunk out to the
selected hashers, and prints the digests either as plain text or JSON.

This is useful when you want multiple checksums for the same file without
reading it repeatedly, or when you want a quick way to compare digests across
algorithms from one command.

## Usage

```bash
omnihash [OPTIONS] [INPUT]
```

`INPUT` is optional. If omitted, or if you pass `-`, the program reads from
standard input.

### Examples

Hash a file with every supported algorithm:

```bash
omnihash path/to/file.bin
```

Hash only the algorithms you want:

```bash
omnihash --algo sha512 --algo blake3 path/to/file.bin
```

Emit machine-readable output:

```bash
omnihash --json path/to/file.bin
```

Read from stdin:

```bash
cat path/to/file.bin | omnihash --algo sha256
```

## Flags

- `-a, --algo <ALGORITHM>`: choose one or more algorithms to run. Repeat the
  flag to select multiple algorithms. If you do not specify any algorithms, the
  program uses all supported algorithms.
- `--json`: print JSON instead of plain text.
- `--buffer-size <BYTES>`: set the input buffer size used while streaming data.
  The default is `1048576` bytes.
- `[INPUT]`: path to the input file. Use `-` or omit the argument to read from
  stdin.

## Supported Algorithms

- `md5`
- `sha1`
- `sha256`
- `sha512`
- `blake3`

## License
omnihash  
Copyright 2026 Patrick Meade.

This program is free software: you can redistribute it and/or modify
it under the terms of the GNU Affero General Public License as published
by the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.

This program is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
GNU Affero General Public License for more details.

You should have received a copy of the GNU Affero General Public License
along with this program.  If not, see <https://www.gnu.org/licenses/>.
