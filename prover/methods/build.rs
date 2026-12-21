fn main() {
    // Compiles prover/methods/guest for the zkVM and generates, into OUT_DIR,
    // `VALUATION_ELF: &[u8]` and `VALUATION_ID: [u32; 8]` from the guest package
    // named `valuation`.
    risc0_build::embed_methods();
}
