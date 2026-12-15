# define

A small command-line dictionary lookup written in Rust. It queries [dictionaryapi.dev](https://dictionaryapi.dev/) and prints the definitions of the first meaning of a word.

## Requirements

- Rust (edition 2024, so a recent stable toolchain)
- Internet access

## Usage

```sh
cargo run --release -- serendipity
```

To install it as a `define` command:

```sh
cargo install --path .
define serendipity
```

Example output:

```
Defining: serendipity
Definition 1: "The faculty of making fortunate discoveries by accident."
```

## Limitations

- Only the first word on the command line is used.
- Only the definitions under the first meaning are printed.
- An unknown word returns no definitions, so nothing is printed after the `Defining:` line.

## Dependencies

`reqwest` (blocking HTTP), `serde`, `serde_json`.
