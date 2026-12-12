# VHS tape for the om-logo artwork plate preview
# Generate: nix shell nixpkgs#vhs -c vhs demos/om-logo.tape
# The shipped assets/om-logo.gif is a real kitty capture; see demos/README.md.

Output assets/om-logo.gif

Set FontSize 9
Set Width 1280
Set Height 720
Set Framerate 20

Hide
Type "go build -o mandir ./cmd/mandir/ && clear"
Enter
Sleep 5s
Show

Type "./mandir -effect om-logo -theme sanatana-linux -duration 8"
Enter
Sleep 8.2s
