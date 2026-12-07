use std::path::PathBuf;

use anyhow::Context;
use clap::Parser;
use ratatui::crossterm::cursor::SetCursorStyle;
use ratatui::crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use ratatui::crossterm::execute;

use inlinegit::app;
use inlinegit::config::Config;
use inlinegit::git::Repo;

/// Terminal UI for staging, reviewing and committing git changes.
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

    if let Err(err) = execute!(
        std::io::stdout(),
        EnableMouseCapture,
        SetCursorStyle::SteadyBar
    ) {
        eprintln!("inlinegit: terminal input modes unavailable: {err}");
    }
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = execute!(
            std::io::stdout(),
            DisableMouseCapture,
            SetCursorStyle::DefaultUserShape
        );
        previous_hook(info);
    }));

    let result = app::run(&mut terminal, repo, config);

    let _ = execute!(
        std::io::stdout(),
        DisableMouseCapture,
        SetCursorStyle::DefaultUserShape
    );
    ratatui::restore();
    result
}
