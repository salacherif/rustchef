# RustChef

A CyberChef-inspired command-line utility written in Rust.

RustChef provides common data transformation, encoding, decoding, hashing, extraction, and analysis operations directly from the terminal. The project focuses on clean architecture, modularity, testing, and reproducibility.

---

## Features

RustChef currently implements 15 operations:

1. Base64 Encode
2. Base64 Decode
3. Hex Encode
4. Hex Decode
5. URL Encode
6. URL Decode
7. SHA-256 Hash
8. MD5 Hash
9. ROT13
10. XOR Encoding
11. Extract IPv4 Addresses
12. Extract Email Addresses
13. Extract URLs
14. Text Statistics
15. Entropy Estimation

Additionally, Base64 encoding supports reading input from a file using the `--file` option.

---

## Project Structure

```
rustchef/
│
├── src/
│   ├── main.rs
│   ├── cli.rs
│   ├── operations.rs
│   └── utils.rs
│
├── samples/
│   ├── input.txt
│   └── mixed.txt
│
├── Cargo.toml
├── Cargo.lock
├── Dockerfile
├── .dockerignore
└── README.md
```

---

## Installation

Clone the repository:

```bash
git clone https://github.com/YOUR_USERNAME/rustchef.git
cd rustchef
```

Build the project:

```bash
cargo build --release
```

Run:

```bash
cargo run -- --help
```

---

## Usage

### Base64 Encode

```bash
cargo run -- base64-encode "hello"
```

Output

```
aGVsbG8=
```

### Base64 Decode

```bash
cargo run -- base64-decode "aGVsbG8="
```

Output

```
hello
```

### SHA-256

```bash
cargo run -- sha256 "hello"
```

### MD5

```bash
cargo run -- md5 "hello"
```

### ROT13

```bash
cargo run -- rot13 "hello"
```

Output

```
uryyb
```

### XOR

```bash
cargo run -- xor "hello" "key"
```

### URL Encode

```bash
cargo run -- url-encode "hello world"
```

### URL Decode

```bash
cargo run -- url-decode "hello%20world"
```

### Extract IP

```bash
cargo run -- extract-ip "IP 192.168.1.1 and 10.0.0.5"
```

### Extract Email

```bash
cargo run -- extract-email "Contact: alice@test.com"
```

### Extract URL

```bash
cargo run -- extract-url "Visit https://example.com"
```

### Text Statistics

```bash
cargo run -- text-stats "hello world"
```

### Entropy

```bash
cargo run -- entropy "hello"
```

---

## Reading Input From a File

Example:

```bash
cargo run -- base64-encode --file samples/input.txt
```

---

## Running Tests

```bash
cargo test
```

---

## Code Formatting

```bash
cargo fmt --check
```

---

## Static Analysis

```bash
cargo clippy -- -D warnings
```

---

## Docker

Build the image:

```bash
docker build -t rustchef .
```

Run:

```bash
docker run --rm rustchef base64-encode hello
```

Reading a mounted file:

```bash
docker run --rm -v "%cd%\samples:/samples" rustchef base64-encode --file /samples/input.txt
```

---

## Dependencies

- clap
- anyhow
- base64
- hex
- sha2
- md5
- regex
- urlencoding

---

## Limitations

- Supports UTF-8 text only.
- XOR operation outputs hexadecimal.
- IPv4 extraction uses regular expressions.
- Does not currently support binary files.

---

## Future Improvements

- File support for every operation.
- Output redirection.
- Chained operations.
- Interactive mode.
- JSON output.

---

## License

This project was developed for educational purposes.
