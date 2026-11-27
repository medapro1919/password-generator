# Password Generator

A command-line password generator written in Rust. Generates random passwords using lowercase letters, uppercase letters, numbers and symbols.

## Features

- Customisable password length.
- Configurable number of digits.
- Configurable number of symbols.
- Uppercase and lowercase letters.
- Operating-system randomness using `OsRng`.
- Unbiased random selection using `gen_range()`.
- Random character shuffling.

## Requirements

- Rust
- Cargo

## Installation

Clone the repository:

```bash
git clone https://github.com/medapro1919/password-generator.git
```

Navigate into the project directory:

```bash
cd password-generator
```

Build the project:

```bash
cargo build --release
```

## Usage

Run the program:

```bash
cargo run --release
```

Follow the prompts to specify the password length, number of digits and number of symbols.

The generated password will be displayed in the terminal.

## Dependencies

- `rand` – Random number generation and shuffling.

## Security

Uses `OsRng` for operating-system randomness and `gen_range()` for unbiased random selection.

This project has not undergone a formal security audit.

## Author

[medapro1919](https://github.com/medapro1919)
