# Technical Architecture Report: CyberChef CLI

**Author:** Maraime (maraime@mariem)  
**Date:** July 4, 2026  
**Course Assignment:** Under the Supervision of Sidi Biha  

---

## 1. Introduction & Objectives
The primary objective of this project was to design and implement a robust, lightweight, and completely reproducible Command Line Interface (CLI) application in Rust inspired by CyberChef. The tool empowers users to perform data transformations, extractions, analytical parsing, and hashing mechanisms securely and rapidly within native shells or isolated containers.

## 2. Architectural Design Choices
The application adopts an decoupled, **modular architecture** separating the user input layer from the execution framework:
* **Frontend Interface (`src/main.rs`)**: Powered by the modern `clap` crate (v4) utilizing the declarative `Parser` and `ValueEnum` macro derives. This provides strong structural argument validation, clear help screens, and robust error recovery patterns.
* **Domain Business Logic (`src/lib.rs`)**: Exposes highly cohesive, atomic computation functions that accept inputs and cleanly return `Result<String, String>` or raw string variables, ensuring no application panics occur unexpectedly.
* **Safe Resource Management**: File operations are isolated within checked standard utilities (`std::fs`), routing underlying system operational failures cleanly back to stderr with code 2 exits rather than crashing.

## 3. Dependency Rationales
The project leverages a minimalistic yet industry-standard set of external library crates managed via `Cargo.toml`:
1. `clap` (v4): For declarative, bulletproof command line syntax compilation.
2. `base64` & `hex`: High-performance binary-to-text converters used widely across cybersecurity tasks.
3. `urlencoding`: Implements secure percentage mutations for Uniform Resource Identifier specifications.
4. `md-5`, `sha1`, `sha2`: Cryptographic digest computation suites compliant with standardized security traits.
5. `regex`: Provides deterministic extraction engines for tracking down IP, Email, and URL configurations inside fuzzy blocks.

## 4. Testing Strategy
The solution employs a thorough automated verification framework inside `tests/ops.rs` spanning 8 broad procedural pipelines tracking all **16 active operations**.
* **Round-Trip Tests**: Validates bidirectional integrity (`encode -> decode == input`) for Base64, Hexadecimal, and URL encoding schemes.
* **Differential/Axiomatic Tests**: Assures cryptographic integrity of hash components against known-answer tests using standard vectors (e.g., `"abc"` test pattern).
* **Edge Case Handlers**: Confirms Shannon Entropy computation properties return baseline mathematical identities (e.g., $H(\text{"aaaa"}) = 0.0$).

---

## 5. Evidence of Execution

### A. Testing Suite (`cargo test`)
*(Prendre une capture d'écran de votre terminal après avoir tapé `cargo test`)*
```text
running 8 tests
test base64_round_trip_works ... ok
test hex_round_trip_works ... ok
test rot13_transforms_text ... ok
test url_round_trip_works ... ok
test xor_works_with_key ... ok
test stats_and_entropy_are_reported ... ok
test hashes_are_stable ... ok
test extraction_helpers_find_expected_values ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s