# omnihash
Every hash on every core all at once

omnihash is a command-line tool for hashing the same input with multiple
algorithms in one pass. It reads the data once, fans each chunk out to the
selected hashers, and prints the digests either as plain text or JSON. It also
supports a few common checksum algorithms like CRC and Adler-32.

This is useful when you want multiple checksums for the same file without
reading it repeatedly, or when you want a quick way to compare digests across
algorithms from one command.

If you do not pass any `--algo` flags, omnihash runs every algorithm it knows
about. You can also pick a specific subset explicitly.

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

The CLI accepts the following canonical algorithm names:

- `adler32`
- `ascon-hash-256`, `belt-hash`
- `blake2b-512`, `blake2s-256`, `blake3`
- `crc32`, `crc32c`, `crc64-ecma`
- `fsb-160`, `fsb-224`, `fsb-256`, `fsb-384`, `fsb-512`
- `gost94-crypto-pro`, `gost94-s2015`, `gost94-test`, `gost94-ua`
- `groestl-224`, `groestl-256`, `groestl-384`, `groestl-512`
- `jh-224`, `jh-256`, `jh-384`, `jh-512`
- `keccak-224`, `keccak-256`, `keccak-384`, `keccak-512`
- `kupyna-224`, `kupyna-256`, `kupyna-384`, `kupyna-512`
- `md2`, `md4`, `md5`
- `ripemd-128`, `ripemd-160`, `ripemd-256`, `ripemd-320`
- `sha1`, `sha1-checked`
- `sha224`, `sha256`, `sha384`, `sha512`, `sha512-224`, `sha512-256`
- `sha3-224`, `sha3-256`, `sha3-384`, `sha3-512`
- `shabal-192`, `shabal-224`, `shabal-256`, `shabal-384`, `shabal-512`
- `sm3`
- `streebog-256`, `streebog-512`
- `tiger`, `tiger2`
- `whirlpool`

The current implementation focuses on fixed-output digest algorithms. XOF-only
families are not exposed yet.

## Future Directions

Some thoughts for expanding this in the future.

### benchmarking

Add a `--bench` flag that benchmarks and reports the speed of each algorithm.

### library crate

Publish an `omnihash` crate to crates.io with an API that makes sense.

### verification

Add a `--check` flag that can verify files against a checkfile,
similar to the way `sha512sum --check checkfile` might work.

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
