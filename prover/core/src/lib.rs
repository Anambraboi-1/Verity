//! Plain Rust shared by the guest and the host. No zkVM dependency.

pub mod canonical;
pub mod journal;
pub mod valuation;

use sha2::{Digest, Sha256};

/// sha256 of `bytes`. The guest builds `sha2` with RISC Zero's accelerator patch
/// (see `prover/methods/guest/Cargo.toml`), so the same call is cheap to prove.
pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// Render a RISC Zero image ID (`[u32; 8]`, the shape the methods crate exports
/// it in) as its canonical 64-character lowercase hex string.
///
/// The eight 32-bit words are serialized little-endian: each word contributes
/// its four bytes least-significant first. That is the same byte order
/// `risc0_zkvm::sha::Digest::as_bytes` produces on a little-endian host, so this
/// string equals the image ID the RISC Zero tooling prints.
///
/// Both `verity-prover execute` and `verity-prover image-id` format the image ID
/// through this one function, so the two can never disagree.
pub fn image_id_hex(id: [u32; 8]) -> String {
    let mut bytes = [0u8; 32];
    for (word, chunk) in id.iter().zip(bytes.chunks_exact_mut(4)) {
        chunk.copy_from_slice(&word.to_le_bytes());
    }
    hex::encode(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_image_id_is_64_zeros() {
        assert_eq!(image_id_hex([0; 8]), "0".repeat(64));
    }

    #[test]
    fn words_are_little_endian() {
        // 0x01020304 serializes as 04 03 02 01.
        let s = image_id_hex([0x0102_0304, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(s.len(), 64);
        assert!(s.starts_with("04030201"));
    }

    #[test]
    fn output_is_lowercase_hex() {
        let s = image_id_hex([0xdead_beef, 0, 0, 0, 0, 0, 0, 0]);
        assert!(s.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
    }
}
