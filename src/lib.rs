#![cfg_attr(not(feature = "std"), no_std)]

use core::fmt;

#[cfg(feature = "std")]
use std::error::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HammingDistanceError {
    LengthMismatch { left: usize, right: usize },
}

impl fmt::Display for HammingDistanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HammingDistanceError::LengthMismatch { left, right } => {
                write!(f, "inputs must have equal length (left: {left}, right: {right})")
            }
        }
    }
}

#[cfg(feature = "std")]
impl Error for HammingDistanceError {}

/// Hamming Distance measures the similarity between two strings of the same length.
/// The Hamming Distance between two strings of the same length is the number of
/// positions at which the corresponding characters are different. Since the length
/// of these strings is equal, we can calculate the Hamming Distance.
pub fn hamming_distance(
    bytes1: &[u8],
    bytes2: &[u8],
) -> Result<usize, HammingDistanceError> {
    if bytes1.len() != bytes2.len() {
        return Err(HammingDistanceError::LengthMismatch {
            left: bytes1.len(),
            right: bytes2.len(),
        });
    }

    let distance: usize = bytes1
        .iter()
        .zip(bytes2)
        .map(|(byte1, byte2)| (byte1 ^ byte2).count_ones() as usize)
        .sum();

    Ok(distance)
}

#[test]
fn test_hamming_distance() {
    let bytes1 = [0b00000000, 0b00000000, 0b00000000, 0b00000000];
    let bytes2 = [0b00000000, 0b00000000, 0b00000000, 0b00000000];
    assert_eq!(hamming_distance(&bytes1, &bytes2), Ok(0));

    let bytes1 = [0b00000000, 0b00000000, 0b00000000, 0b00000000];
    let bytes2 = [0b00000000, 0b00000000, 0b00000000, 0b00000001];
    assert_eq!(hamming_distance(&bytes1, &bytes2), Ok(1));

    let bytes1 = [0b00000000, 0b00000000, 0b00000000, 0b00000000];
    let bytes2 = [0b00000000, 0b00000000, 0b00000000, 0b00000010];
    assert_eq!(hamming_distance(&bytes1, &bytes2), Ok(1));

    let bytes1 = [0b00000000, 0b00000000, 0b00000000, 0b00000000];
    let bytes2 = [0b00000000, 0b00000000, 0b00000000, 0b00000011];
    assert_eq!(hamming_distance(&bytes1, &bytes2), Ok(2));

    let bytes1 = [0b00000000, 0b00000000, 0b00000000, 0b00000000];
    let bytes2 = [0b00000000, 0b00000000, 0b00000000, 0b00000100];
    assert_eq!(hamming_distance(&bytes1, &bytes2), Ok(1));

    let bytes1 = [0b00000000, 0b00000000, 0b00000000, 0b00000000];
    let bytes2 = [0b00000000, 0b00000000, 0b00000000, 0b00000101];
    assert_eq!(hamming_distance(&bytes1, &bytes2), Ok(2));

    let bytes1 = [0b00000000, 0b00000000, 0b00000000, 0b00000000];
    let bytes2 = [0b00000000, 0b00000000, 0b00000000, 0b11111111];
    assert_eq!(hamming_distance(&bytes1, &bytes2), Ok(8));

    let bytes1 = [0b00000000, 0b00000000, 0b00000000, 0b00000000];
    let bytes2 = [0b00000000, 0b11111111, 0b00000000, 0b11111111];
    assert_eq!(hamming_distance(&bytes1, &bytes2), Ok(16));

    let bytes1 = [0b00000000, 0b00000000, 0b00000000, 0b00000000];
    let bytes2 = [0b00000000, 0b11111111, 0b11111111, 0b11111111];
    assert_eq!(hamming_distance(&bytes1, &bytes2), Ok(24));

    let bytes1 = [0b00000000, 0b00000000, 0b00000000, 0b00000000];
    let bytes2 = [0b11111111, 0b11111111, 0b11111111, 0b11111111];
    assert_eq!(hamming_distance(&bytes1, &bytes2), Ok(32));

    let bytes1 = [0b00000000, 0b11111111, 0b00000000, 0b11111111];
    let bytes2 = [0b11111111, 0b00000000, 0b11111111, 0b00000000];
    assert_eq!(hamming_distance(&bytes1, &bytes2), Ok(32));

    let bytes1 = [0b10101010, 0b01010101, 0b10101010, 0b01010101];
    let bytes2 = [0b01010101, 0b10101010, 0b01010101, 0b10101010];
    assert_eq!(hamming_distance(&bytes1, &bytes2), Ok(32));

    let bytes1 = [0b10101010, 0b01010101, 0b00000000, 0b01010101];
    let bytes2 = [0b01010101, 0b10101010, 0b00000000, 0b10101010];
    assert_eq!(hamming_distance(&bytes1, &bytes2), Ok(24));

    let bytes1 = [0b00000000, 0b00000000, 0b00000000];
    let bytes2 = [0b00000000, 0b00000000, 0b00000000, 0b00000000];
    assert_eq!(
        hamming_distance(&bytes1, &bytes2),
        Err(HammingDistanceError::LengthMismatch {
            left: 3,
            right: 4
        })
    );
}
