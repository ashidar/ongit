# Records docs/demo.gif from the scratch repository in demo/.
#
#   brew install vhs
#   cargo build --release
#   vhs docs/demo.tape      # run from the repository root
#
# The tape resets the demo index, starts inlinegit with a throw-away config
# (inline diff, narrow sidebar) so the GIF is deterministic, and records an
# example sequence of keypresses.

Output docs/demo.gif

Set Shell "zsh"
Set FontFamily "Menlo"
Set FontSize 15
Set Width 1360
Set Height 720
Set Padding 8
Set BorderRadius 6
Set TypingSpeed 40ms
Set PlaybackSpeed 1.5

Hide
Type 'cfg=$(mktemp -d); mkdir -p $cfg/inlinegit; cp docs/demo-config.toml $cfg/inlinegit/config.toml; cd demo && git reset -q && git add src/discounts.rs && XDG_CONFIG_HOME=$cfg ../target/release/inlinegit'
Enter
Sleep 2.5s
Show

Sleep 1.2s
Type "g"
Sleep 700ms
Type "j"
Sleep 1.6s
Type "t"
Sleep 2.2s
Type "t"
Sleep 1.2s
Type "j"
Sleep 350ms
Type "j"
Sleep 350ms
Type "j"
Sleep 900ms
Type "v"
Type "j"
Type "j"
Sleep 900ms
Space
Sleep 1.8s
Escape
Type "h"
Sleep 600ms
Type "c"
Sleep 800ms
Type "demo: stage selected lines"
Sleep 1.2s
Escape
Type "h"
Sleep 600ms
Tab
Sleep 1.4s
Type "j"
Sleep 450ms
Type "j"
Sleep 1.6s
Hide
Type "q"
Sleep 500ms
