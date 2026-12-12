# VHS tape for the sanatana-logo artwork plate preview
# Generate: nix shell nixpkgs#vhs -c vhs demos/sanatana-logo.tape
# The shipped assets/sanatana-logo.gif is a real kitty capture; see demos/README.md.

Output assets/sanatana-logo.gif

Set FontSize 9
Set Width 1280
Set Height 720
Set Framerate 20

Hide
Type "go build -o mandir ./cmd/mandir/ && clear"
Enter
Sleep 5s
Show

Type "./mandir -effect sanatana-logo -theme sanatana-linux -duration 8"
Enter
Sleep 8.2s
