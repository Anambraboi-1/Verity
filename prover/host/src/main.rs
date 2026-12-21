use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use risc0_zkvm::{default_executor, ExecutorEnv};
use verity_prover_core::image_id_hex;
use verity_prover_methods::{VALUATION_ELF, VALUATION_ID};

/// Verity RISC Zero prover CLI.
#[derive(Parser)]
#[command(name = "verity-prover", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Execute the guest on an input file (no proof) and print one JSON object:
    /// {"image_id": "<hex>", "journal": "<hex>", "cycles": <n>}.
    Execute {
        /// Path to the input artifact; its raw bytes are fed to the guest.
        #[arg(long)]
        input: PathBuf,
    },
    /// Print the 64-character lowercase hex image ID of the embedded guest, and
    /// nothing else.
    ImageId,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::ImageId => run_image_id(),
        Command::Execute { input } => run_execute(input),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            // 1 = host or infrastructure failure (clap already uses 2/64 for
            // usage errors before we get here).
            ExitCode::from(1)
        }
    }
}

fn run_image_id() -> anyhow::Result<()> {
    let mut stdout = std::io::stdout().lock();
    writeln!(stdout, "{}", image_id_hex(VALUATION_ID))?;
    Ok(())
}

fn run_execute(input: PathBuf) -> anyhow::Result<()> {
    let bytes = std::fs::read(&input)
        .map_err(|e| anyhow::anyhow!("cannot read input {}: {e}", input.display()))?;

    let env = ExecutorEnv::builder().stdin(bytes.as_slice()).build()?;

    // NOTE (version-sensitive): the executor / session-info API has changed
    // across risc0 releases. Confirm `default_executor().execute`, the journal
    // accessor (`session.journal.bytes`) and the cycle count (`session.cycles()`)
    // against the version pinned in prover/Cargo.toml.
    let session = default_executor().execute(env, VALUATION_ELF)?;
    let cycles = session.cycles();
    let journal = session.journal.bytes;

    let output = serde_json::json!({
        "image_id": image_id_hex(VALUATION_ID),
        "journal": hex::encode(&journal),
        "cycles": cycles,
    });
    println!("{output}");
    Ok(())
}
