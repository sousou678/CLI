# CyberChef CLI

A modern, fast, and modular command-line utility written in Rust, inspired by CyberChef. It allows security analysts and developers to apply common data transformation, encoding, decoding, hashing, extraction, and analysis operations directly from the terminal.

## Features

This tool implements **16 operations** grouped into 5 distinct categories:

* **Encoding/Decoding:** Base64 (`base64-encode`, `base64-decode`), Hexadecimal (`hex-encode`, `hex-decode`), URL encoding (`url-encode`, `url-decode`).
* **Simple Crypto:** ROT13 cipher (`rot13`), Bitwise XOR encryption/decryption (`xor`).
* **Cryptographic Hashing:** MD5 (`md5`), SHA-1 (`sha1`), SHA-256 (`sha256`).
* **Data Extraction:** URLs (`extract-urls`), Email addresses (`extract-emails`), IPv4 addresses (`extract-ips`).
* **Analysis:** Text statistics (`stats`), Shannon Entropy estimation (`entropy`).

---

## Installation

### Prerequisites
Ensure you have the Rust toolchain installed (Rustc 1.94+).

### Compilation
Build the optimized release binary from the project root directory:
```bash
cargo build --release