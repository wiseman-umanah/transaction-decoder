# Transaction Decoder

A small command-line tool written in Rust that reads a raw Bitcoin transaction in hexadecimal and prints a JSON summary of its inputs and outputs.

## Usage

Run the program and paste a raw transaction hex string on standard input:

```sh
cargo run --release
```

Then enter the hex-encoded transaction and press Enter. The decoded JSON is written to standard output. You can also pipe a value in:

```sh
printf '%s\n' '<raw-transaction-hex>' | cargo run --release
```

## Output

The JSON includes the transaction version and locktime, input and output counts, parsed input and output data, and the sum of output values in satoshis. Output scripts are labeled `P2PKH`, `P2SH`, or `UNKNOWN` based on their script pattern. The input data includes the previous transaction hash bytes and a displayed hex value, the output index, unlocking script, and sequence. Output data includes the value, locking script, and script type.

## Current scope

This is an early parser for the traditional (non-SegWit) transaction layout. Transaction input and output counts are currently read as single-byte values, so CompactSize-encoded counts above 252 are not supported. Script lengths use CompactSize encoding. SegWit transactions and script types beyond the two patterns above are not decoded.

## Build

Requires a Rust toolchain. Build with:

```sh
cargo build --release
```
