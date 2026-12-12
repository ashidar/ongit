English | [日本語](README.ja.md)

# ongit

VS Code's Source Control view, in your terminal.

![ongit demo](docs/demo.gif)

ongit is a TUI for everyday git work: see staged and unstaged changes, read
diffs, stage files, hunks or individual lines, and commit — without leaving the
keyboard. The command is `og`.

Status: `0.5` (macOS and Linux). The Source Control view is split into
**Repositories**, **Changes** and **Graph** sections like modern editors.
Reading status and diffs, inline and side-by-side diff views with line wrapping
and an adjustable split, per-file stage/discard hover actions, file/hunk/line
staging, unstaging, discarding, committing with hooks, browsing commit history,
fetch / pull / push, a working-tree Explorer, editor tabs, in-place file editing
and syntax highlighting are implemented. Branch management, stashes and conflict
resolution are planned for later releases; file history/blame is not implemented
yet.

## Why not lazygit?

- **It is a Source Control view, not a git client.** lazygit is built around
  panels for branches, stashes and rebases; ongit covers the editor
  workflow — changes, diffs, staging, commits. Reach for lazygit when you need
  the rest.
- **Diffs are the main surface.** Changes are read per file, inline or
  side-by-side, with an overview ruler, so you can see the change before you
  stage it.
- **Stage by line, not by file.** Select lines with `v` and ongit builds a
  minimal patch, while commit hooks, filters and credential helpers still run
  through the `git` CLI.

## Install

macOS, through the project's Homebrew tap:

```sh
brew install ashidar/tap/ongit
```

Any platform with a Rust toolchain:

```sh
cargo install ongit
```

- Releases: <https://github.com/ashidar/ongit/releases>
- Tap: <https://github.com/ashidar/homebrew-tap>
- crates.io: <https://crates.io/crates/ongit>

Every release ships a universal (Apple Silicon + Intel) tarball and a
ready-to-use formula. Without the tap you can download
`ongit-<version>-universal-apple-darwin.tar.gz` and `ongit.rb` from the
release, then:

```sh
brew install --formula ./ongit.rb
```

Update with `brew upgrade ongit`.

On Linux, download the static
`ongit-<version>-x86_64-unknown-linux-musl.tar.gz` from the release,
extract it, and place the binary somewhere on your `PATH`.

From a checkout:

```sh
cargo install --path .
```

## Usage

```sh
og            # open the repository containing the current directory
og ~/src/app  # or a specific path
```

`og` also opens a plain directory that is not a git repository: the Explorer
and file editor work normally, while Source Control and Graph stay empty and
show a "not a git repository" notice. The Explorer is the default activity, so
opening a folder starts in the file tree.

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
| `w` | toggle line wrapping |
| `[` / `]` | adjust the side-by-side split |
| `d` | discard working tree changes (asks first) |
| `D` | discard all working tree changes (asks first) |
| `s` / `u` | stage all / unstage all |
| `c` / `A` | write a commit message / amend HEAD |
| `enter` | open/edit a file, or commit while editing the message |
| `ctrl+s` | save the active file |
| `alt+enter` | newline in the commit message |
| `↑` / `↓` | move between message lines while editing |
| `m` | section menu (show/hide Repositories, Changes, Graph) |
| `f` / `p` / `P` | fetch / pull / push |
| `r` | refresh |
| `L` | git command log |
| `?` | help |
| `q`, `Ctrl+Q` | quit, asking to save unsaved files |
| `Ctrl+C` | force quit (copies the selection when one is active) |

Collapsed regions between hunks are shown as `⋯ N lines hidden` rows; click one
to load more context around that area. A two-column overview ruler on the right
edge maps deletions (left) and additions (right) across the whole file, and a
grey thumb shows the range currently visible in the diff pane.

The **Graph** section shows `git log --graph` for all refs. Move through it
with `j` / `k` (or the wheel) and the selected commit's message and patch
appear in the main pane.

`f`, `p` and `P` run fetch, pull and push without leaving the UI. They run in
the background, so a slow network keeps the interface responsive; progress and
the result appear in a small toast at the bottom-right (press `L` for git's full
output).
Pull and push use the current branch's configured upstream. Network commands
never prompt: if authentication is missing they fail with git's message
instead of freezing the terminal.

![Source Control Graph](docs/screenshot-graph.png) The ☰ button at the right of the *SOURCE CONTROL* title bar (or `m`) toggles
which sections are visible; each section title can also be clicked to collapse
or expand it. The ⟳, ? and ☰ icons are clickable and highlight on hover.

The layout is also mouse-aware: hovering a change highlights the row and reveals
`+` / `↶` actions for staging or discarding it (`−` unstages a staged file).
Clicking the row shows its diff, clicking `Stage Hunk` on a hunk header stages
that hunk, and clicking the `+` / `−` in a line's gutter stages or unstages just
that line (in both inline and side-by-side views). In side-by-side view, dragging
the middle `│` divider resizes the two panes; `[` / `]` move it in steps. Click
or drag lines in either pane to select them, `Ctrl+C` copies just that side
(line numbers are not included), and `Enter` opens the working-tree file at the
selected line for editing.

The activity bar on the far left switches between the working-tree Explorer
and Source Control. It uses Nerd Font icons by default and falls back to plain
Unicode when `icons = "unicode"` is set in the configuration. The Source Control
icon shows the total number of staged and unstaged files as a small badge. In
the Explorer, click a folder to expand or collapse it and a file to open it in
a tab. Diffs and files share the tab bar at the top of the editor; click a tab
to switch and `×` to close. Files opened from the Explorer are editable: they
open in edit mode, `Ctrl+S` saves, `Esc` switches to view mode, and `Enter`
returns to editing. Clicking in the body places the caret under the pointer and
starts editing there; drag with the mouse or hold Shift and use the arrows to
select text, then `Ctrl+C` copies it. Copying goes through the platform helper
(`pbcopy`, `wl-copy`, `xclip` or `xsel`) and falls back to the OSC 52 escape
sequence. Quitting with unsaved files asks whether to save them before exiting.
Open files are syntax-highlighted for Rust, Markdown, TOML,
JSON, YAML, Python, JavaScript/TypeScript, shell scripts, C/C++ and Go, with
logical line numbers in a gutter next to the text.

Clicking the message box lets
you type, and the commit area uses a framed message field that grows from one
to ten lines as you type (`Alt+Enter` inserts a newline), with a compact
`✓` / `▾` split button underneath. The field border turns blue while editing.
ongit places the terminal's real cursor in the field while editing, so IME
composition (including Japanese input) appears inside the input box. The scroll wheel moves through the list
and the diff. (Terminal text
selection usually still works with the terminal's modifier key, e.g. Option on
macOS.)

Untracked files are shown as all-added hunks. Discarding an untracked file
moves it to the macOS Trash rather than deleting it outright.

## Configuration

`$XDG_CONFIG_HOME/ongit/config.toml` (or `~/.config/ongit/config.toml`):

```toml
watch = true
refresh_debounce_ms = 300
context_lines = 3
theme = "dark"             # or "terminal" for the terminal's 16 colours
icons = "nerd"             # or "unicode" without a patched font
diff_mode = "auto"         # auto, inline, side-by-side
wrap = true                # wrap long diff lines in both layouts
side_by_side_split = 50    # left pane percentage (10-90)
sidebar_width = 36         # optional; omitted means responsive
show_repositories = true
show_changes = true
show_graph = true
```

Changing the sidebar width, the side-by-side split, the section menu, the `t`
diff layout or the `w` line-wrapping setting writes these values back to the
same file, so the layout is restored on the next start. The file is rewritten
atomically; ongit's own UI changes replace the file (hand-written comments are
not preserved).

`diff_mode = "auto"` uses side-by-side when the diff pane is at least 70
columns wide and inline otherwise. Pressing `t` switches at runtime. Long lines
wrap in both layouts by default; set `wrap = false` or press `w` to clip them
instead. In side-by-side view, drag the middle divider or press `[` / `]` to
change the split; `side_by_side_split` stores the left pane's percentage.

The configuration follows the XDG convention (`$XDG_CONFIG_HOME`), which is
common for CLI tools on macOS as well as Linux. ongit never writes inside
the Homebrew prefix.

## Design

- **All git operations go through the `git` CLI.** Commit hooks, filters and
  credential helpers behave exactly as they do in a terminal, and the binary
  has no C dependencies.
- **Status comes from `git status --porcelain=v2 -z`.** No parsing of
  human-readable output, no quoting surprises.
- **Diffs are requested per file**, so huge repositories never produce a
  whole-tree diff. Both inline and side-by-side layouts are rendered from the
  same per-file diff, so staging works in either view.
- **Partial staging builds a minimal patch** containing only the selected lines
  and feeds it to `git apply --cached`. Unstage and discard build the reverse
  patch, so unselected changes stay exactly where they were.
- **Untracked files** are rendered as all-added hunks, as VS Code does.
- **Fetch, pull and push run on a worker thread** with terminal prompts and
  editors disabled, so the UI stays responsive and a missing credential fails
  fast instead of blocking the TUI.
- **The layout follows VS Code's Source Control view**: an activity bar for the
  Explorer and Source Control, commit input at the top of the Changes section,
  Staged Changes above Changes, right-aligned status letters, hunk headers with
  stage actions, and tabs for diffs and files. The default palette is a dark
  editor palette; set `theme = "terminal"` to inherit your terminal colours.

## Development

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo run -- .
```

The `demo/` directory is a scratch repository for manual UI checks and is
ignored by Git.

Translations live next to this file as `README.<lang>.md` (`README.ja.md` for
Japanese). When you add or update one, keep the language bar at the top in sync
across every file.

### Versioning and releases

ongit uses semantic versioning. The Homebrew version comes from the Git
tag, while the binary reports `Cargo.toml`'s version, so bump both together:

1. Set `version = "0.5.0"` in `Cargo.toml`.
2. Run `cargo check` so `Cargo.lock` picks up the new version.
3. Commit and tag:

```sh
git add Cargo.toml Cargo.lock
git commit -m "release: v0.5.0"
git tag v0.5.0
git push origin main --tags
```

GitHub Actions (`.github/workflows/release.yml`) then:

- builds `aarch64-apple-darwin` and `x86_64-apple-darwin` and `lipo`s them into
  a universal macOS binary
- builds a static `x86_64-unknown-linux-musl` Linux binary
- publishes a GitHub release with both tarballs, checksums and a filled-in
  `ongit.rb`
- updates `Formula/ongit.rb` in the Homebrew tap

macOS release builds run on `macos-15-intel`, the standard Intel runner (macOS
13 is retired and the arm64 standard runners are not available to this
project). Both architectures are cross-compiled, so the resulting binary is
universal. The Linux binary is built on `ubuntu-latest` against musl, so it is
statically linked and does not depend on the host glibc version.

The tap is `<owner>/homebrew-tap`. To enable the automatic formula update:

1. Create `<owner>/homebrew-tap` and push it to GitHub.
2. Create a fine-grained token with **Contents: Read and write** on the tap and
   store it as the `TAP_TOKEN` repository secret.
3. Push a `v*` tag.

If `TAP_TOKEN` is absent the release still succeeds and the tap update is
skipped with a log message. Set `TAP_REPOSITORY` in the workflow to use a
different tap name. The formula's homepage and download URL are generated from
the actual repository (`@REPOSITORY@` in `packaging/ongit.rb.in`).

### Roadmap and limitations

- Branch management, stash and conflict resolution are not implemented yet.
- The Graph is read-only (no checkout, branch creation or commit actions).
  File history and blame are not implemented.
- Expanded diff gaps cannot be collapsed again after expanding.
- Published Linux binaries target x86_64 (musl). Other architectures can build
  from source.
- `brew install ongit` without a tap requires homebrew-core adoption; the
  current tap formula installs a prebuilt universal binary, while a core
  formula would need to build from source.

## License

MIT

## Trademarks

Visual Studio Code is a trademark of Microsoft Corporation. ongit is an
independent project and is not affiliated with or endorsed by Microsoft.
