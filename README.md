# hamming-distance

[![CI](https://github.com/sbeskur/hamming/actions/workflows/ci.yml/badge.svg)](https://github.com/sbeskur/hamming/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/sbeskur/hamming/branch/main/graph/badge.svg)](https://codecov.io/gh/sbeskur/hamming)

Compute the Hamming distance between two equal-length byte slices.

## Usage

Add the dependency:

```toml
[dependencies]
hamming = "0.1.0"
```

Call the function:

```rust
use hamming::hamming_distance;

let a = [0b00001111, 0b10101010];
let b = [0b00001110, 0b10101011];

let distance = hamming_distance(&a, &b).expect("same length");
assert_eq!(distance, 2);
```

## Error handling

`hamming_distance` returns a `Result` so you can handle length mismatches:

```rust
use hamming::{hamming_distance, HammingDistanceError};

let a = [0u8; 3];
let b = [0u8; 4];

assert_eq!(
    hamming_distance(&a, &b),
    Err(HammingDistanceError::LengthMismatch { left: 3, right: 4 })
);
```

## Features

This crate is `no_std` by default. The `std` feature enables integration with
standard error handling (implements `std::error::Error`).

- Default: `no_std` (no `std` feature enabled)
- Optional: `std` feature

### Enable `std`

Command line:

```bash
cargo build --features std
```

As a dependency:

```toml
[dependencies]
hamming = { version = "0.1.0", features = ["std"] }
```

### Use `no_std`

`no_std` is the default, so no special flags are needed:

```bash
cargo build
```

If you previously enabled default features in your own crate, you can still
force `no_std` like this:

```toml
[dependencies]
hamming = { version = "0.1.0", default-features = false }
```
