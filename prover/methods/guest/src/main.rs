use std::io::Read;

use risc0_zkvm::guest::env;
use sha2::{Digest, Sha256};

/// Guest: read all input bytes from stdin, hash them with sha256 and commit the
/// 32-byte digest to the journal. No serde framing (per the scaffold issue).
fn main() {
    let mut input = Vec::new();
    env::stdin()
        .read_to_end(&mut input)
        .expect("failed to read guest input");

    let digest = Sha256::digest(&input);
    env::commit_slice(digest.as_slice());
}
