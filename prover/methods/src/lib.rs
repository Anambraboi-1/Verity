//! Embedded guest artifacts generated at build time by `risc0_build`.
//!
//! Exposes `VALUATION_ELF: &[u8]` (the guest program) and
//! `VALUATION_ID: [u32; 8]` (its image ID), named after the guest package
//! `valuation`.
include!(concat!(env!("OUT_DIR"), "/methods.rs"));
