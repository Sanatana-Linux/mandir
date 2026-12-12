# VHS tape for the kali-yantra artwork plate preview
# Generate: nix shell nixpkgs#vhs -c vhs demos/kali-yantra.tape
# The shipped assets/kali-yantra.gif is a real kitty capture; see demos/README.md.

Output assets/kali-yantra.gif

Set FontSize 9
Set Width 1280
Set Height 720
Set Framerate 20

Hide
Type "go build -o mandir ./cmd/mandir/ && clear"
Enter
Sleep 5s
Show

Type "./mandir -effect kali-yantra -theme sanatana-linux -duration 8"
Enter
Sleep 8.2s
