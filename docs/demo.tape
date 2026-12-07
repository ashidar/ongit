# Records docs/demo.gif from the scratch repository in demo/.
#
#   brew install vhs
#   cargo build --release
#   vhs docs/demo.tape      # run from the repository root
#
# The tape resets the demo index, starts inlinegit with a throw-away config
# (inline diff, narrow sidebar) so the GIF is deterministic, and records an
# example sequence of keypresses.
#
# The demo working tree is expected to look like this (demo/ is a scratch
# repository and is not committed):
#
#   M src/checkout.rs    the apply_coupon hunk and the GB postal-code fix
#   ? src/discounts.rs   new coupon module
#   ? todo.md            untracked notes
#
# The recording selects the first hunk, stages a few of its lines, writes a
# commit message and opens the graph, so the GIF shows the diff view, the
# side-by-side layout and line staging rather than a brand-new file.

Output docs/demo.gif

Set Shell "zsh"
Set FontFamily "Menlo"
Set FontSize 15
Set Width 1360
Set Height 720
Set Padding 8
Set BorderRadius 6
Set TypingSpeed 40ms
Set PlaybackSpeed 1.15

Hide
Type 'cfg=$(mktemp -d); mkdir -p $cfg/inlinegit; cp docs/demo-config.toml $cfg/inlinegit/config.toml; cd demo && git reset -q && XDG_CONFIG_HOME=$cfg ../target/release/inlinegit'
Enter
Sleep 2.5s
Show

Sleep 2.4s
Type "t"
Sleep 2.4s
Type "t"
Sleep 900ms
Type "j"
Sleep 220ms
Type "j"
Sleep 220ms
Type "j"
Sleep 220ms
Type "j"
Sleep 220ms
Type "j"
Sleep 700ms
Type "v"
Sleep 350ms
Type "j"
Sleep 250ms
Type "j"
Sleep 250ms
Type "j"
Sleep 700ms
Space
Sleep 2.2s
Escape
Type "h"
Sleep 500ms
Type "c"
Sleep 500ms
Type "feat: add apply_coupon"
Sleep 1.2s
Escape
Type "h"
Sleep 500ms
Tab
Sleep 1.4s
Type "j"
Type "j"
Sleep 2.0s
Hide
Type "q"
Sleep 500ms
