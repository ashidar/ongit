# inlinegit

VS Code's Source Control view, in your terminal.

inlinegit is a TUI for everyday git work: see staged and unstaged changes, read
diffs, stage files, hunks or individual lines, and commit — without leaving the
keyboard.

```text
┌─────────────────────────────────┬───────────────────────────────────────────┐
│ SOURCE CONTROL             ⟳ ?  │ src/main.rs  Index ↔ Working Tree  t inline│
│ ▾ REPOSITORIES                1 │  @@ -10,6 +10,8 @@           Stage Hunk     │
│   ▤ my-app  ⑂ main             │   10   fn main() {      │  10   fn main() {  │
│ ▾ CHANGES                     3 │   11 - println!("old"); │  11 + println!("new");│
│ ┌─────────────────────────────┐ │   12   other();         │  12   other();    │
│ │ Message (Enter to commit)   │ │                         │  13 + println!("extra");│
│ └─────────────────────────────┘ │   13   }                │  14   }           │
│  ▾ Staged Changes   1        −  │                                           │
│    src/main.rs               M  │                                           │
│  ▾ Changes   2         +   ↶    │                                           │
│    notes.md                  ?  │                                           │
│    README.md                 M  │                                           │
│ ▾ GRAPH  ⑂ main               2 │                                           │
│ * a1b2c3d  main fix: checkout   │                                           │
│ * e4f5g6h  initial commit       │                                           │
├─────────────────────────────────┴───────────────────────────────────────────┤
│ ⑂ main    ● 1 staged    ● 2 changes                     space stage   ? help │
└─────────────────────────────────────────────────────────────────────────────┘
```

Status: `0.1` (macOS). The Source Control view is split into **Repositories**,
**Changes** and **Graph** sections like VS Code. Reading status and diffs,
inline and side-by-side diff views, file/hunk/line staging, unstaging,
discarding, committing with hooks, and browsing commit history are implemented. Remotes,
branches, stashes, conflict resolution and history are planned for later
releases.

## Install

Published through the project's Homebrew tap:

```sh
brew install ashidar/tap/inlinegit
```

Every release ships a universal (Apple Silicon + Intel) tarball and a
ready-to-use formula. Without the tap you can download
`inlinegit-<version>-universal-apple-darwin.tar.gz` and `inlinegit.rb` from the
release, then:

```sh
brew install --formula ./inlinegit.rb
```

From a checkout:

```sh
cargo install --path .
```

## Usage

```sh
inlinegit            # open the repository containing the current directory
inlinegit ~/src/app  # or a specific path
```

| Key | Action |
| --- | --- |
| `j` / `k`, `↑` / `↓` | move selection / diff cursor |
| `g` / `G` | first / last |
| `PgUp` / `PgDn` | page |
| `tab` | changes → graph → diff → commit message |
| `h` / `l` | sidebar / diff |
| `space` | stage / unstage the file, hunk or selected lines |
| `v` | start a line-range selection in the diff |
| `t` | toggle inline / side-by-side diff |
| `d` | discard working tree changes (asks first) |
| `D` | discard all working tree changes (asks first) |
| `s` / `u` | stage all / unstage all |
| `c` / `A` | write a commit message / amend HEAD |
| `enter` | commit while editing the message |
| `alt+enter` | newline in the commit message |
| `m` | section menu (show/hide Repositories, Changes, Graph) |
| `r` | refresh |
| `L` | git command log |
| `?` | help |
| `q`, `Ctrl+C` | quit |

Collapsed regions between hunks are shown as `⋯ N lines hidden` rows; click one
to load more context around that area. A two-column overview ruler on the right
edge maps deletions (left) and additions (right) across the whole file, and a
grey thumb shows the range currently visible in the diff pane.

The **Graph** section shows `git log --graph` for all refs. Move through it
with `j` / `k` (or the wheel) and the selected commit's message and patch
appear in the main pane. The ☰ button at the right of the *SOURCE CONTROL* title bar (or `m`) toggles
which sections are visible; each section title can also be clicked to collapse
or expand it. The ⟳, ? and ☰ icons are clickable and highlight on hover.

The layout is also mouse-aware: hovering a file highlights the row, clicking
it shows its diff, clicking `Stage Hunk` on a hunk header stages that hunk,
and clicking the `+` / `−` in a line's gutter stages or unstages just that
line (in both inline and side-by-side views). Clicking the message box lets
you type, and the commit area uses a framed message field that grows from one
to ten lines as you type (`Alt+Enter` inserts a newline), with a compact
`✓` / `▾` split button underneath. The field border turns blue while editing.
inlinegit places the terminal's real cursor in the field while editing, so IME
composition (including Japanese input) appears inside the input box. The scroll wheel moves through the list
and the diff. (Terminal text
selection usually still works with the terminal's modifier key, e.g. Option on
macOS.)

Untracked files are shown as all-added hunks. Discarding an untracked file
moves it to the macOS Trash rather than deleting it outright.

## Configuration

`$XDG_CONFIG_HOME/inlinegit/config.toml` (or `~/.config/inlinegit/config.toml`):

```toml
watch = true
refresh_debounce_ms = 300
context_lines = 3
theme = "vscode"           # or "terminal" for the terminal's 16 colours
diff_mode = "auto"         # auto, inline, side-by-side
sidebar_width = 36         # optional; omitted means responsive
show_repositories = true
show_changes = true
show_graph = true
```

Changing the sidebar width, the section menu or the `t` diff layout writes
these values back to the same file, so the layout is restored on the next
start. The file is rewritten atomically; inlinegit's own UI changes replace
the file (hand-written comments are not preserved).

`diff_mode = "auto"` uses side-by-side when the diff pane is at least 70
columns wide and inline otherwise. Pressing `t` switches at runtime.

## Design

- **All git operations go through the `git` CLI.** Behaviour stays identical to
  VS Code (commit hooks, filters, credential helpers) and the binary has no C
  dependencies.
- **Status comes from `git status --porcelain=v2 -z`.** No parsing of
  human-readable output, no quoting surprises.
- **Diffs are requested per file**, so huge repositories never produce a
  whole-tree diff. Both inline and side-by-side layouts are rendered from the
  same per-file diff, so staging works in either view.
- **Partial staging builds a minimal patch** containing only the selected lines
  and feeds it to `git apply --cached`. Unstage and discard build the reverse
  patch, so unselected changes stay exactly where they were.
- **Untracked files** are rendered as all-added hunks, like VS Code.
- **The layout follows VS Code's Source Control view**: commit input at the top
  of the sidebar, Staged Changes above Changes, right-aligned status letters,
  hunk headers with stage actions, and a blue status bar. The default palette
  is VS Code Dark+; set `theme = "terminal"` to inherit your terminal colours.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo run -- .
```

### Releasing

Releases are built by `.github/workflows/release.yml`: pushing a `v*` tag
produces a universal macOS binary, checksums and a filled-in Homebrew formula.

The workflow also updates the Homebrew tap when `TAP_TOKEN` is configured:

1. Create `<owner>/homebrew-tap` (for example with `brew tap-new owner/tap`)
   and push it to GitHub.
2. Create a fine-grained token with **Contents: Read and write** on the tap
   repository and store it as the `TAP_TOKEN` repository secret.
3. Push a `v*` tag. The release is published first, then
   `packaging/update-tap.sh` copies `Formula/inlinegit.rb` into the tap and
   pushes the commit.

If `TAP_TOKEN` is absent, the release still succeeds and the tap update is
skipped with a log message. The tap repository is
`<owner>/homebrew-tap`; set `TAP_REPOSITORY` in the workflow to use a different
name. The formula's homepage and download URL are generated from the actual
repository (`@REPOSITORY@` in `packaging/inlinegit.rb.in`).

## License

MIT
