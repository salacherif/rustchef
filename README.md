# RustChef

A CyberChef-inspired command-line utility written in Rust.

RustChef provides common data transformation, encoding, decoding, hashing, extraction, and text analysis operations directly from the terminal. The project was developed as part of a Rust programming course and focuses on modularity, testing, reproducibility, and clean command-line interface design.

---

# Features

RustChef implements the following operations:

| Operation | Description |
|-----------|-------------|
| Base64 Encode | Encode text into Base64 |
| Base64 Decode | Decode Base64 text |
| Hex Encode | Encode text into hexadecimal |
| Hex Decode | Decode hexadecimal text |
| URL Encode | Encode URLs |
| URL Decode | Decode URLs |
| SHA-256 | Compute SHA-256 hash |
| MD5 | Compute MD5 hash |
| ROT13 | Apply ROT13 cipher |
| XOR | XOR encoding with a key |
| Extract IP | Extract IPv4 addresses |
| Extract Email | Extract email addresses |
| Extract URL | Extract HTTP/HTTPS URLs |
| Text Statistics | Count characters, words, lines and bytes |
| Entropy | Estimate Shannon entropy |

---

# Bonus Feature

RustChef also supports reading input from a text file for Base64 encoding.

Example:

```bash
cargo run -- base64-encode --file samples/input.txt
```

---

# Project Structure

```
rustchef/
│
├── samples/
│   ├── input.txt
│   └── mixed.txt
│
├── screenshots/
│   ├── 01_project_structure.png
│   ├── 02_help.png
│   ├── 03_base64.png
│   ├── 04_hashing.png
│   ├── 05_extraction.png
│   ├── 06_cargo_test.png
│   ├── 07_cargo_fmt.png
│   ├── 08_cargo_clippy.png
│   ├── 09_docker_build.png
│   ├── 10_docker_run.png
│   └── 11_docker_file.png
│
├── src/
│   ├── main.rs
│   ├── cli.rs
│   ├── operations.rs
│   └── utils.rs
│
├── Cargo.toml
├── Cargo.lock
├── Dockerfile
├── .dockerignore
└── README.md
```

---

# Installation

Clone the repository:

```bash
git clone https://github.com/salacherif/rustchef.git
cd rustchef
```

Build:

```bash
cargo build
```

Run:

```bash
cargo run -- --help
```

---

# Usage Examples

## Base64 Encode

```bash
cargo run -- base64-encode hello
```

Output

```
aGVsbG8=
```

---

## Base64 Decode

```bash
cargo run -- base64-decode aGVsbG8=
```

Output

```
hello
```

---

## Hex Encode

```bash
cargo run -- hex-encode hello
```

---

## Hex Decode

```bash
cargo run -- hex-decode 68656c6c6f
```

---

## SHA-256

```bash
cargo run -- sha256 hello
```

---

## MD5

```bash
cargo run -- md5 hello
```

---

## ROT13

```bash
cargo run -- rot13 hello
```

Output

```
uryyb
```

---

## XOR

```bash
cargo run -- xor hello key
```

---

## URL Encode

```bash
cargo run -- url-encode "hello world"
```

---

## URL Decode

```bash
cargo run -- url-decode hello%20world
```

---

## Extract IP

```bash
cargo run -- extract-ip "IP 192.168.1.1 and 10.0.0.5"
```

---

## Extract Email

```bash
cargo run -- extract-email "Contact: alice@test.com"
```

---

## Extract URL

```bash
cargo run -- extract-url "Visit https://example.com"
```

---

## Text Statistics

```bash
cargo run -- text-stats "hello world"
```

---

## Entropy

```bash
cargo run -- entropy hello
```

---

# Testing

Run all tests:

```bash
cargo test
```

---

# Formatting

```bash
cargo fmt --check
```

---

# Static Analysis

```bash
cargo clippy -- -D warnings
```

---

# Docker

Build the Docker image:

```bash
docker build -t rustchef .
```

Run:

```bash
docker run --rm rustchef base64-encode hello
```

Run using a mounted file:

```bash
docker run --rm -v "%cd%\samples:/samples" rustchef base64-encode --file /samples/input.txt
```

---

# Dependencies

- clap
- anyhow
- regex
- sha2
- md5
- base64
- hex
- urlencoding

---

# Execution Evidence

Execution screenshots are available in the **screenshots/** directory.

They include:

- Project structure
- Help message
- Base64 encoding
- Hashing operations
- Extraction operations
- cargo test
- cargo fmt
- cargo clippy
- Docker build
- Docker run
- File input example

---

# Limitations

- UTF-8 text only
- IPv4 extraction only
- Binary files are not supported
- File input is currently implemented for Base64 encoding

---

# Future Improvements

- File support for every operation
- Output file option
- Interactive mode
- JSON output
- Chained transformations

---

# License

This project was developed for educational purposes as part of a Rust programming course.
