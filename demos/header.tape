# VHS tape for the README header banner (assets/header.txt)
# Generate: nix shell nixpkgs#vhs -c vhs demos/header.tape
# The shipped assets/header.gif is rendered with VHS; see demos/README.md.

Output assets/header.gif

Set FontSize 200
Set Width 1600
Set Height 300
Set Framerate 30

Hide
Type "go build -o mandir ./cmd/mandir/ && cd assets && clear"
Enter
Sleep 5s
Show

Type "../mandir -effect beam-text -file header.txt -auto -display -theme sanatana-linux -duration 5"
Enter
Sleep 5.2s
