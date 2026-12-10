# VHS tape file for generating rain.mp4
# Install vhs: go install github.com/charmbracelet/vhs@latest
# Generate: vhs demos/rain.tape

Output assets/rain.mp4

Set FontSize 14
Set Width 1200
Set Height 600
Set Theme "TokyoNight"

# Tokyo Night theme
Type "./mandir -effect rain -theme tokyo-night -duration 3"
Enter
Sleep 3.2s
Ctrl+C

# Solarized theme
Type "./mandir -effect rain -theme solarized -duration 3"
Enter
Sleep 3.2s
Ctrl+C

# Gruvbox theme
Type "./mandir -effect rain -theme gruvbox -duration 3"
Enter
Sleep 3.2s
Ctrl+C

# Nord theme
Type "./mandir -effect rain -theme nord -duration 3"
Enter
Sleep 3.2s
