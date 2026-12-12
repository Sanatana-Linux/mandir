# VHS tape for the trishakti-logo artwork plate preview
# Generate: nix shell nixpkgs#vhs -c vhs demos/trishakti-logo.tape
# The shipped assets/trishakti-logo.gif is a real kitty capture; see demos/README.md.

Output assets/trishakti-logo.gif

Set FontSize 9
Set Width 1280
Set Height 720
Set Framerate 20

Hide
Type "go build -o mandir ./cmd/mandir/ && clear"
Enter
Sleep 5s
Show

Type "./mandir -effect trishakti-logo -theme sanatana-linux -duration 8"
Enter
Sleep 8.2s
