mod cli;
mod tui;

use anyhow::{bail, Context, Result};
use clap::Parser;
use cli::{Cli, Command};
use tour_core::{Session, TourConfig, TourSpec};

fn main() -> Result<()> {
    // Structured logging — RUST_LOG=tour_core=debug,tour_cli=info
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("tour_cli=info".parse()?)
                .add_directive("tour_core=info".parse()?),
        )
        .with_target(false)
        .compact()
        .init();

    let cli = Cli::parse();

    match cli.command {
        Command::Start { issue, spec, repo } => cmd_start(issue, spec, repo),
        Command::List  { repo }              => cmd_list(repo),
    }
}

// ── tour start ───────────────────────────────────────────────────────────────

fn cmd_start(
    issue: u64,
    spec_path: Option<std::path::PathBuf>,
    repo: std::path::PathBuf,
) -> Result<()> {
    let config = TourConfig::load(&repo)
        .context("failed to load .tour/config.toml")?;

    let path = spec_path.unwrap_or_else(|| config.spec_path(&repo, issue));

    let spec = TourSpec::load(&path).with_context(|| {
        format!(
            "could not load tour spec from {}\n\
             Tip: create one at .tour/{issue}.yaml or pass --spec <path>",
            path.display()
        )
    })?;

    let stop_count = spec.len();
    let title = spec.meta.issue_title.clone();

    let session = Session::new(spec)
        .context("failed to create session")?;

    // Print a brief header before entering the TUI
    eprintln!();
    eprintln!("  tour  ·  issue #{issue}  ·  {stop_count} stops");
    if let Some(t) = title {
        eprintln!("  {t}");
    }
    eprintln!();

    tui::run(session, &repo)?;

    eprintln!();
    eprintln!("  Session ended.");
    eprintln!("  Notes are saved in memory only for now — persistence comes in Phase 3.");
    eprintln!();

    Ok(())
}

// ── tour list ────────────────────────────────────────────────────────────────

fn cmd_list(repo: std::path::PathBuf) -> Result<()> {
    let tour_dir = repo.join(".tour");

    if !tour_dir.exists() {
        bail!(
            "no .tour/ directory found in {}\n\
             Run `tour start --issue <N>` to begin.",
            repo.display()
        );
    }

    let mut found = false;

    for entry in std::fs::read_dir(&tour_dir)
        .with_context(|| format!("could not read {}", tour_dir.display()))?
    {
        let entry = entry?;
        let path  = entry.path();

        if path.extension().and_then(|e| e.to_str()) == Some("yaml") {
            println!("  {}", path.display());
            found = true;
        }
    }

    if !found {
        println!("  No tour specs found in {}", tour_dir.display());
        println!("  Create one at .tour/<issue-number>.yaml");
    }

    Ok(())
}