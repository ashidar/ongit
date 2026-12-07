use std::path::PathBuf;

use anyhow::Context;
use clap::Parser;

use inlinegit::app;
use inlinegit::config::Config;
use inlinegit::git::Repo;

/// VS Code-like source control in your terminal.
#[derive(Debug, Parser)]
#[command(name = "inlinegit", version, about, long_about = None)]
struct Args {
    /// Path inside the repository (defaults to the current directory)
    #[arg(default_value = ".")]
    path: PathBuf,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let repo = Repo::discover(&args.path)
        .with_context(|| format!("failed to open {}", args.path.display()))?;
    let config = Config::load();

    let mut terminal = ratatui::init();
    let result = app::run(&mut terminal, repo, config);
    ratatui::restore();
    result
}
