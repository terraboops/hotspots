use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "ash",
    version = "0.1.0",
    about = "Attention Sink Harness for LLM Evaluation"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    #[arg(short, long, global = true)]
    pub config: Option<PathBuf>,

    #[arg(long, global = true)]
    pub seed: Option<u64>,

    #[arg(short, long, action = clap::ArgAction::Count, global = true)]
    pub verbose: u8,
}

#[derive(Subcommand)]
pub enum Command {
    Generate(GenerateArgs),
    Quick(QuickArgs),
    Validate(ValidateArgs),
    Init(InitArgs),
}

#[derive(Args)]
pub struct GenerateArgs {
    #[arg(short, long, default_value = "./output")]
    pub output: PathBuf,

    #[arg(short, long, value_delimiter = ',', default_value = "jsonl")]
    pub format: Vec<String>,

    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Args)]
pub struct QuickArgs {
    #[arg(short, long)]
    pub needle: String,

    #[arg(short, long)]
    pub answer: String,

    #[arg(short, long)]
    pub question: String,

    #[arg(short, long, default_value = "narrative")]
    pub haystack_type: String,

    #[arg(short, long, default_value = "8192")]
    pub context_length: usize,

    #[arg(short, long, default_value = "0.5")]
    pub position: f64,
}

#[derive(Args)]
pub struct ValidateArgs {
    #[arg(short, long)]
    pub config: PathBuf,
}

#[derive(Args)]
pub struct InitArgs {
    #[arg(short, long, default_value = "full")]
    pub template: String,

    #[arg(short, long, default_value = "config.toml")]
    pub output: PathBuf,
}
