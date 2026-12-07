//! Repository mutations: staging, unstaging, discarding and committing.
//!
//! All commands run through the `git` CLI so hooks, filters and the user's
//! configuration behave exactly as they would in a terminal.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};

use super::Repo;
use super::status::{Change, Kind};

/// Whether the repository has at least one commit.
pub fn has_head(repo: &Repo) -> bool {
    repo.run(&["rev-parse", "--verify", "--quiet", "HEAD"])
        .map(|output| output.status.success())
        .unwrap_or(false)
}

pub fn stage(repo: &Repo, path: &str) -> Result<()> {
    run(repo, &["add", "--", path])
}

pub fn stage_all(repo: &Repo) -> Result<()> {
    run(repo, &["add", "-A"])
}

pub fn unstage(repo: &Repo, path: &str) -> Result<()> {
    if has_head(repo) {
        run(repo, &["restore", "--staged", "--", path])
    } else {
        // Before the first commit there is no HEAD to restore from.
        run(repo, &["rm", "--cached", "--quiet", "--", path])
    }
}

pub fn unstage_all(repo: &Repo) -> Result<()> {
    if has_head(repo) {
        run(repo, &["restore", "--staged", "--", "."])
    } else {
        run(
            repo,
            &["rm", "--cached", "--recursive", "--quiet", "--", "."],
        )
    }
}

/// Discard the working tree changes of a tracked file. Untracked files are
/// moved to the macOS trash instead of being deleted outright.
pub fn discard(repo: &Repo, change: &Change) -> Result<()> {
    if change.kind == Kind::Unmerged {
        bail!("resolve the conflict before discarding it");
    }
    if change.kind == Kind::Untracked {
        return move_to_trash(&repo.root().join(&change.path));
    }
    run(repo, &["restore", "--", &change.path])
}

/// Apply a patch produced by [`super::patch::build`]. `cached` targets the
/// index (staging/unstaging) and otherwise the working tree (discarding).
pub fn apply_patch(repo: &Repo, patch: &str, cached: bool) -> Result<()> {
    let mut args = vec!["apply", "--recount", "--whitespace=nowarn"];
    if cached {
        args.push("--cached");
    }
    args.push("-");
    let output = repo.run_with_stdin(&args, patch.as_bytes())?;
    if !output.status.success() {
        bail!("{}", failure_text(&output));
    }
    Ok(())
}

/// Create a commit and return the short hash.
pub fn commit(repo: &Repo, message: &str, amend: bool) -> Result<String> {
    let mut args = vec!["commit"];
    if amend {
        args.push("--amend");
    }
    args.extend_from_slice(&["-F", "-"]);
    let output = repo.run_with_stdin(&args, message.as_bytes())?;
    if !output.status.success() {
        bail!("{}", failure_text(&output));
    }
    let head = repo.read(&["rev-parse", "--short", "HEAD"])?;
    Ok(String::from_utf8_lossy(&head).trim().to_string())
}

/// The full message of HEAD, used to prefill amend.
pub fn last_commit_message(repo: &Repo) -> Result<String> {
    let raw = repo.read(&["log", "-1", "--format=%B"])?;
    Ok(String::from_utf8_lossy(&raw).trim_end().to_string())
}

/// Environment shared by commands that talk to a remote. A TUI has no
/// terminal to prompt on and no editor to open, so git should fail cleanly
/// instead of waiting forever.
const NETWORK_ENV: &[(&str, &str)] = &[
    ("GIT_TERMINAL_PROMPT", "0"),
    ("GIT_EDITOR", "true"),
    ("GIT_MERGE_AUTOEDIT", "no"),
];

/// Fetch from the default remote and return a short, human-readable summary.
pub fn fetch(repo: &Repo) -> Result<String> {
    let output = network(repo, &["fetch"])?;
    Ok(summarize(&output, "Already up to date"))
}

/// Pull the current branch from its upstream. `--no-edit` keeps a merge
/// commit from opening an editor.
pub fn pull(repo: &Repo) -> Result<String> {
    let output = network(repo, &["pull", "--no-edit"])?;
    Ok(summarize(&output, "Already up to date"))
}

/// Push the current branch to its upstream.
pub fn push(repo: &Repo) -> Result<String> {
    let output = network(repo, &["push"])?;
    Ok(summarize(&output, "Everything up-to-date"))
}

fn network(repo: &Repo, args: &[&str]) -> Result<std::process::Output> {
    let output = repo.run_with_env(args, NETWORK_ENV)?;
    if !output.status.success() {
        bail!("{}", failure_text(&output));
    }
    Ok(output)
}

fn summarize(output: &std::process::Output, fallback: &str) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let text = if stdout.trim().is_empty() {
        stderr.as_ref()
    } else {
        stdout.as_ref()
    };
    text.lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or(fallback)
        .to_string()
}

fn run(repo: &Repo, args: &[&str]) -> Result<()> {
    let output = repo.run(args)?;
    if !output.status.success() {
        bail!("{}", failure_text(&output));
    }
    Ok(())
}

fn failure_text(output: &std::process::Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let text = if stderr.trim().is_empty() {
        stdout.trim()
    } else {
        stderr.trim()
    };
    if text.is_empty() {
        format!("git exited with {}", output.status)
    } else {
        text.to_string()
    }
}

fn move_to_trash(path: &Path) -> Result<()> {
    let trash = trash_dir()?;
    fs::create_dir_all(&trash).with_context(|| format!("failed to create {}", trash.display()))?;

    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "untitled".to_string());
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or(0);
    let mut destination = trash.join(format!("{name}.{stamp}"));
    let mut suffix = 1u32;
    while destination.exists() {
        destination = trash.join(format!("{name}.{stamp}.{suffix}"));
        suffix += 1;
    }

    match fs::rename(path, &destination) {
        Ok(()) => Ok(()),
        Err(_) => {
            // Cross-device moves can fail; fall back to a real delete.
            if path.is_dir() {
                fs::remove_dir_all(path)
            } else {
                fs::remove_file(path)
            }
            .with_context(|| format!("failed to remove {}", path.display()))
        }
    }
}

fn trash_dir() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("INLINEGIT_TRASH_DIR") {
        return Ok(PathBuf::from(dir));
    }
    let home = std::env::var_os("HOME").context("HOME is not set")?;
    Ok(PathBuf::from(home).join(".Trash"))
}
