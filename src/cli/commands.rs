use std::fs;
use std::path::Path;

use crate::cli::{GenerateArgs, InitArgs, QuickArgs, ValidateArgs};

pub fn run_generate(
    args: &GenerateArgs,
    config_path: Option<std::path::PathBuf>,
    seed: Option<u64>,
) -> anyhow::Result<()> {
    println!("Generating test suite...");
    Ok(())
}

pub fn run_quick(args: &QuickArgs, seed: Option<u64>) -> anyhow::Result<()> {
    println!("Running quick test...");
    Ok(())
}

pub fn run_validate(args: &ValidateArgs) -> anyhow::Result<()> {
    println!("Validating config...");
    Ok(())
}

pub fn run_init(args: &InitArgs) -> anyhow::Result<()> {
    println!("Creating template config file...");
    Ok(())
}
