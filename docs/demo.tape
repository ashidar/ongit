# Records docs/demo.gif from a throw-away copy of the demo/ scratch repository.
#
#   brew install vhs expect   # macOS; install expect with your package manager on Linux
#   cargo build --release
#   vhs docs/demo.tape        # run from the repository root
#
# docs/run-demo.sh copies demo/, rewinds the local scratch commit at the tip and
# applies the following working-tree changes:
#
#   M src/checkout.rs    the apply_coupon hunk and the GB postal-code fix
#   ? src/discounts.rs   new coupon module
#   ? todo.md            untracked notes
#
# The recording starts in the Explorer, clicks the Source Control activity,
# selects checkout.rs, switches to side-by-side and back, stages a few lines,
# writes and commits a message, then opens the graph. The commit only touches
# the temporary copy, so the scratch repository is left alone.
#
# The click is injected by docs/demo.exp, because VHS cannot send mouse events.
# CaskaydiaCove Nerd Font is used so the activity and list icons render.

Output "docs/demo.gif"

Set Shell "zsh"
Set FontFamily "CaskaydiaCove Nerd Font"
Set FontSize 15
Set Width 1360
Set Height 720
Set Padding 8
Set BorderRadius 6
Set TypingSpeed 40ms
Set PlaybackSpeed 1.15

Hide
Type 'DEMO_CLICK_DELAY=6000 docs/run-demo.sh'
Enter
Sleep 3.5s
Show
Sleep 3.5s

# Load the first change so the diff pane has something to show.
Type "j"
Sleep 300ms
Type "k"
Sleep 1.4s

# Show both diff layouts.
Type "t"
Sleep 2.2s
Type "t"
Sleep 900ms

# Move to the apply_coupon hunk and select three added lines.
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

# Write and commit the message.
Escape
Type "h"
Sleep 500ms
Type "c"
Sleep 500ms
Type "feat: apply coupon discounts"
Sleep 1.2s
Enter
Sleep 2.5s

# Show the new commit in the graph.
Tab
Sleep 1.4s
Type "j"
Type "j"
Sleep 2.0s

Hide
Type "q"
Sleep 500ms
