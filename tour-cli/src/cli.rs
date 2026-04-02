use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name    = "tour",
    about   = "A guided navigation layer for unfamiliar codebases",
    version,
    propagate_version = true,
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Start an interactive tour for a GitHub issue.
    Start {
        /// GitHub issue number.
        #[arg(long, short)]
        issue: u64,

        /// Path to a tour spec YAML file.
        /// Defaults to `.tour/<issue>.yaml` or `examples/issue_<issue>.yaml`.
        #[arg(long)]
        spec: Option<PathBuf>,

        /// Path to the repository root.
        #[arg(long, default_value = ".")]
        repo: PathBuf,
    },

    /// List available tour specs in `.tour/`.
    List {
        #[arg(long, default_value = ".")]
        repo: PathBuf,
    },
}