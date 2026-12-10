package main

import (
	"flag"
	"fmt"
	"os"
	"os/signal"
	"path/filepath"
	"strings"
	"sync"
	"syscall"
	"time"

	"github.com/Nomadcxx/mandir/animations"
	"github.com/Nomadcxx/mandir/internal/artfile"
	"github.com/Nomadcxx/mandir/internal/termcell"
	"github.com/Nomadcxx/mandir/internal/termtext"
	"golang.org/x/term"
)

const banner = `▕██▙  ▟██▎  ▐██▙   ██▙ ▕█▊ ▐███▇▇▄  ██▏▕████▇▖
▕█▉▜▙▟█▜█▎ ▗█▛▐█▌  ██▜▙▕█▊ ▐█▌  ▜█▋ ██▏▕██▃▟█▋
▕█▊▝██▘▐█▎ ██▙▅██▖ █▉ ▜██▊ ▐█▌ ▁▟█▌ ██▏▕██▀▜█▄
▕█▊    ▐█▎▐█▘▔▔▔█▉ █▉  ▜█▊ ▐████▀▘  ██▏▕█▉  ▜█▍

Terminal Animation Library
`

// wrapText wraps text to fit within the specified width
// findAssetFile searches for an asset file in multiple locations.
// Priority order: user writable directories first, then system read-only paths.
// A candidate only counts when it is a readable regular file, so an unreadable
// or directory entry earlier in the list does not shadow a good match later.
func findAssetFile(filename string) string {
	// Get the directory containing the binary
	exePath, err := os.Executable()
	var binaryDir string
	if err == nil {
		binaryDir = filepath.Dir(exePath)
	}

	locations := assetSearchPaths(filename, os.Getenv("HOME"), binaryDir)

	for _, path := range locations {
		f, openErr := os.Open(path)
		if openErr != nil {
			continue
		}
		info, statErr := f.Stat()
		f.Close()
		if statErr == nil && info.Mode().IsRegular() {
			return path
		}
	}

	return ""
}

// assetShareDirs are the install layouts searched after user and local paths.
// Tests replace this with a temporary directory that stands in for the share path.
var assetShareDirs = []string{
	filepath.Join("/usr/local/share/mandir", "assets"),
	filepath.Join("/usr/share/mandir", "assets"),
}

// userAssetsDataDir is where the TUI saves new art: $XDG_DATA_HOME/mandir,
// defaulting to ~/.local/share/mandir.  A relative or empty XDG_DATA_HOME is
// ignored per the XDG spec.
// ponytail: duplicated from tui/files.go rather than adding a shared package for one
// function; move it into a shared package if a third copy appears.
func userAssetsDataDir(home string) string {
	base := os.Getenv("XDG_DATA_HOME")
	if base == "" || !filepath.IsAbs(base) {
		base = filepath.Join(home, ".local", "share")
	}
	return filepath.Join(base, "mandir", "assets")
}

// assetSearchPaths returns candidate paths for an asset file.
// home is the user home directory; binaryDir is the directory containing the executable (empty if unknown).
func assetSearchPaths(filename, home, binaryDir string) []string {
	// Priority order matches TUI for consistency:
	// 1. User-writable directories (where TUI saves exports)
	// 2. Local relative paths
	// 3. Binary-relative path
	// 4. System install paths (read-only)
	locations := []string{}
	// A packaged install (Nix, distro) points at its own asset directory.
	if dir := os.Getenv("MANDIR_ASSETS"); filepath.IsAbs(dir) {
		locations = append(locations, filepath.Join(dir, filename))
	}
	if home != "" {
		locations = append(locations,
			filepath.Join(home, "mandir", "assets", filename), // Legacy checkout (writable)
			filepath.Join(userAssetsDataDir(home), filename),  // Where the TUI saves new art
		)
	}
	locations = append(locations,
		filepath.Join("assets", filename),    // ./assets/ (current dir)
		filepath.Join("../assets", filename), // ../assets/ (parent dir, for TUI context)
		filename,                             // Bare filename in current directory
	)

	if binaryDir != "" {
		locations = append(locations, filepath.Join(binaryDir, "assets", filename))
	}

	// Packaged installs use the mandir share name, with texts under assets/.
	for _, dir := range assetShareDirs {
		locations = append(locations, filepath.Join(dir, filename))
	}

	return locations
}

// resolveTextFile reads text from a file, falling back to the shared MANDIR.txt asset search.
// Every read goes through artfile.Read: art packs are downloaded, and an
// unbounded file sizes the canvas.
// warning is set when the requested path was missing and the MANDIR.txt fallback was used.
func resolveTextFile(file string) (text string, warning string, err error) {
	if file != "" {
		data, readErr := artfile.Read(file)
		if readErr == nil {
			return data, "", nil
		}

		// A bare name like MANDIR2.txt or an exported art file is not a cwd path:
		// search the asset directories for that name before giving up on it.
		// Names with a path component are left alone so an asset dir is never
		// probed with a traversal-like relative path.
		if !filepath.IsAbs(file) && filepath.Base(file) == file {
			if assetPath := findAssetFile(file); assetPath != "" {
				data, assetErr := artfile.Read(assetPath)
				if assetErr == nil {
					return data, "", nil
				}
			}
		}

		fallbackPath := findAssetFile("MANDIR.txt")
		if fallbackPath != "" {
			data, readErr = artfile.Read(fallbackPath)
			if readErr == nil {
				warning = fmt.Sprintf("Warning: Could not read %s, using %s\n", termtext.Printable(file), termtext.Printable(fallbackPath))
				return data, warning, nil
			}
		}

		return "", "", fmt.Errorf("Error: Could not read file %s and could not find fallback MANDIR.txt", termtext.Printable(file))
	}

	fallbackPath := findAssetFile("MANDIR.txt")
	if fallbackPath != "" {
		data, readErr := artfile.Read(fallbackPath)
		if readErr == nil {
			return data, "", nil
		}
		return "", "", fmt.Errorf("Error: Could not read MANDIR.txt from %s", termtext.Printable(fallbackPath))
	}

	return "", "", fmt.Errorf("Error: Could not find MANDIR.txt in any asset location")
}

// effectFileText loads -file for pour, print, and blackhole.
// blackhole with an empty file returns no text so the effect stays in particle mode.
// Every other case uses the same asset search as the other text effects.
func effectFileText(effect, file string) (string, string, error) {
	if effect == "blackhole" && file == "" {
		return "", "", nil
	}
	return resolveTextFile(file)
}

// exitWithError restores the cursor hidden by main's terminal setup, prints msg
// and exits 1. Use it instead of os.Exit after setup: os.Exit skips main's
// deferred cursor restore.
func exitWithError(msg string) {
	fmt.Print("\033[?25h")
	fmt.Println(msg)
	os.Exit(1)
}

// presentTextFile prints a fallback warning and exits on error, matching readTextFile.
func presentTextFile(text, warning string, err error) string {
	if warning != "" {
		fmt.Print(warning)
		time.Sleep(time.Second)
	}
	if err != nil {
		exitWithError(err.Error())
	}
	return text
}

// isKnownEffect reports whether name is dispatched by main's effect switch.
func isKnownEffect(name string) bool {
	for _, known := range animations.GetEffectNames() {
		if name == known {
			return true
		}
	}
	return false
}

// readTextFile reads text from a file with fallback to MANDIR.txt.
func readTextFile(file string) string {
	return presentTextFile(resolveTextFile(file))
}

func wrapText(text string, width int) string {
	if width <= 0 {
		width = 80
	}

	lines := strings.Split(text, "\n")
	var wrappedLines []string

	for _, line := range lines {
		// If line is empty, keep it
		if strings.TrimSpace(line) == "" {
			wrappedLines = append(wrappedLines, "")
			continue
		}

		// If line fits, keep it
		if len(line) <= width {
			wrappedLines = append(wrappedLines, line)
			continue
		}

		// Wrap long lines
		words := strings.Fields(line)
		currentLine := ""

		for _, word := range words {
			// If word itself is longer than width, break it
			if len(word) > width {
				if currentLine != "" {
					wrappedLines = append(wrappedLines, currentLine)
					currentLine = ""
				}
				// Split long word
				for len(word) > width {
					wrappedLines = append(wrappedLines, word[:width])
					word = word[width:]
				}
				currentLine = word
				continue
			}

			// Try adding word to current line
			testLine := currentLine
			if testLine != "" {
				testLine += " "
			}
			testLine += word

			if len(testLine) <= width {
				currentLine = testLine
			} else {
				// Start new line with this word
				if currentLine != "" {
					wrappedLines = append(wrappedLines, currentLine)
				}
				currentLine = word
			}
		}

		// Add remaining line
		if currentLine != "" {
			wrappedLines = append(wrappedLines, currentLine)
		}
	}

	return strings.Join(wrappedLines, "\n")
}

// fallbackTerminalSize returns the detected terminal size, or 80x24 when
// GetSize fails or reports a zero winsize. Some non-tty fds return 0x0
// without an error, which would otherwise construct effects with height 0.
func fallbackTerminalSize(width, height int, err error) (int, int) {
	if err != nil || width <= 0 || height <= 0 {
		return 80, 24
	}
	return width, height
}

// interruptWatcher reports Ctrl+C / SIGTERM by closing quit.
// stop only closes done. The signal path never sends on a channel stop
// closes, so a SIGTERM that arrives as the runner exits cannot panic
// with "send on closed channel".
type interruptWatcher struct {
	quit chan struct{}
	done chan struct{}
	once sync.Once
}

func newInterruptWatcher() *interruptWatcher {
	return &interruptWatcher{
		quit: make(chan struct{}),
		done: make(chan struct{}),
	}
}

func (w *interruptWatcher) stop() {
	w.once.Do(func() { close(w.done) })
}

func (w *interruptWatcher) deliverInterrupt() {
	close(w.quit)
}

func (w *interruptWatcher) handle(sig <-chan os.Signal) {
	select {
	case <-sig:
		w.deliverInterrupt()
	case <-w.done:
	}
}

// setupKeyboardInterrupt sets up signal handling for Ctrl+C.
// The returned stop func is idempotent and must be called on exit.
func setupKeyboardInterrupt() (<-chan struct{}, func()) {
	sigChan := make(chan os.Signal, 1)
	signal.Notify(sigChan, os.Interrupt, syscall.SIGTERM)

	w := newInterruptWatcher()
	go func() {
		defer signal.Stop(sigChan)
		w.handle(sigChan)
	}()

	return w.quit, w.stop
}

func showHelp() {
	fmt.Print(banner)
	fmt.Println("Usage: mandir [options]")
	fmt.Println()
	fmt.Println("Quick Start:")
	fmt.Println("  mandir                          # Fire effect with default theme")
	fmt.Println("  mandir -effect matrix           # Matrix rain")
	fmt.Println("  mandir-tui                      # Interactive browser (recommended)")
	fmt.Println()
	fmt.Println("Options:")
	fmt.Println("  -effect   string   Animation effect (default: fire)")
	fmt.Println("  -theme    string   base16 color scheme (default: sanatana-linux)")
	fmt.Println("  -duration int      Duration in seconds, 0=infinite (default: 10)")
	fmt.Println("  -file     string   Text file for text-based effects")
	fmt.Println("  -auto              Auto-size canvas (beam-text only)")
	fmt.Println("  -display           Hold at final state (beam-text only)")
	fmt.Println()
	fmt.Println("Effects:")
	fmt.Println("  " + strings.Join(animations.GetEffectNames(), ", "))
	fmt.Println()
	fmt.Printf("Themes:\n  %d bundled base16 schemes, e.g. sanatana-linux, dracula, nord, monokai, gruvbox-dark-hard\n", len(animations.GetThemeNames()))
	fmt.Println()
	fmt.Println("Examples:")
	fmt.Println("  mandir -effect fire -theme nord -duration 30")
	fmt.Println("  mandir -effect fire-text -file MANDIR.txt -theme dracula -duration 0")
	fmt.Println("  mandir -effect aquarium -theme dracula -duration 0")
	fmt.Println("  mandir -effect beam-text -file art.txt -auto -display -theme nord")
	fmt.Println()
	fmt.Println("For more info: https://github.com/Nomadcxx/mandir")
}

func main() {
	effect := flag.String("effect", "fire", "Animation effect (fire, matrix, rain, fireworks)")
	theme := flag.String("theme", animations.DefaultTheme, "Color theme (base16 scheme name)")
	duration := flag.Int("duration", 10, "Duration in seconds (0 = infinite)")
	file := flag.String("file", "", "Text file for text-based effects")
	auto := flag.Bool("auto", false, "Auto-size canvas to fit text (beam-text only)")
	display := flag.Bool("display", false, "Display mode: complete once and hold (beam-text only)")
	help := flag.Bool("h", false, "Show help")
	flag.BoolVar(help, "help", false, "Show help")
	showVersion := flag.Bool("version", false, "Show version")

	flag.Usage = showHelp
	flag.Parse()

	if *help {
		showHelp()
		return
	}

	if *showVersion {
		fmt.Printf("mandir version %s\n", animations.GetLibraryVersion())
		return
	}

	// Validate before touching the terminal so a typo never clears the screen
	// or leaves the cursor hidden.
	if !isKnownEffect(*effect) {
		fmt.Printf("Unknown effect: %s\n", termtext.Printable(*effect))
		fmt.Println("Available: " + strings.Join(animations.GetEffectNames(), ", "))
		os.Exit(1)
	}

	// Get terminal size. A 0x0 winsize is not an error on some fds.
	width, height := fallbackTerminalSize(term.GetSize(int(os.Stdout.Fd())))

	// Setup terminal
	fmt.Print("\033[2J\033[H")   // Clear screen
	fmt.Print("\033[?25l")       // Hide cursor
	defer fmt.Print("\033[?25h") // Show cursor on exit

	// Use a wall-clock duration while retaining a nominal frame budget for
	// staged effects that need to finish their reveal within the selected time.
	clock := newCLIFrameClock(*duration)
	defer clock.stop()

	switch *effect {
	case "higgs-field":
		runAnimation(animations.NewHiggsFieldEffect(width, height, *theme), clock)
	case "ak-47-text":
		var rifle *animations.AK47Animation
		text, err := readAK47Artwork(*file)
		if err == nil {
			rifle, err = animations.NewAK47TextEffect(width, height, *theme, text)
		}
		if err != nil {
			exitWithError(termtext.Printable(err.Error()))
		}
		runAnimation(rifle, clock)
	case "ak-47":
		runAnimation(animations.NewAK47Effect(width, height, *theme), clock)
	case "l2a1-sar":
		runAnimation(animations.NewL2A1SAREffect(width, height, *theme), clock)
	case "jason", "nymphe-der-flora", "lowe", "grabfigur",
		"laocoon-and-his-sons", "brandenburg-gate", "engel", "aspasia", "st-nepomuk", "lion-statue",
		"f-14-tomcat", "f-15e-strike-eagle", "f-22-raptor", "fa-18e-super-hornet":
		model, err := animations.NewRotatingModelEffect(*effect, width, height, *theme)
		if err != nil {
			exitWithError(err.Error())
		}
		runAnimation(model, clock)
	case "great-wave", "wasteland":
		create := animations.NewGreatWaveEffect
		if *effect == "wasteland" {
			create = animations.NewWastelandEffect
		}
		scene, err := create(width, height, *theme)
		if err != nil {
			exitWithError(err.Error())
		}
		runAnimation(scene, clock)
	case "fire":
		runFire(width, height, *theme, clock)
	case "fire-text":
		runFireText(width, height, *theme, *file, clock)
	case "matrix":
		runMatrix(width, height, *theme, clock)
	case "matrix-art":
		runMatrixArt(width, height, *theme, *file, clock)
	case "fireworks":
		runFireworks(width, height, *theme, clock)
	case "rain":
		runRain(width, height, *theme, clock)
	case "rain-art":
		runRainArt(width, height, *theme, *file, clock)
	case "pour":
		runPour(width, height, *theme, *file, clock)
	case "print":
		runPrint(width, height, *theme, *file, clock)
	case "decrypt":
		runDecrypt(width, height, *theme, *file, clock)
	case "beams":
		runBeams(width, height, *theme, clock)
	case "beam-text":
		runBeamText(width, height, *theme, *file, *auto, *display, clock)
	case "ring-text":
		runRingText(width, height, *theme, *file, clock)
	case "blackhole":
		runBlackhole(width, height, *theme, *file, clock)
	// WIP: blackhole-particles is currently broken (terminal scrolling issue)
	// case "blackhole-particles":
	// 	runBlackhole(width, height, *theme, "", clock)
	case "aquarium":
		runAquarium(width, height, *theme, clock)
	case "skull":
		runSkull(width, height, *theme, clock)
	case "sonar":
		runSonar(width, height, *theme, clock)
	case "cracktro":
		runCracktro(width, height, *theme, clock)
	case "om-logo":
		runLogoSpin(width, height, *theme, "om-logo", clock)
	case "trishakti-logo":
		runLogoSpin(width, height, *theme, "trishakti-logo", clock)
	case "kali-yantra":
		runLogoSpin(width, height, *theme, "kali-yantra", clock)
	case "sanatana-logo":
		runLogoSpin(width, height, *theme, "sanatana-logo", clock)
	case "cross-logo":
		runLogoSpin(width, height, *theme, "cross", clock)
	default:
		exitWithError("Unknown effect: " + termtext.Printable(*effect))
	}
}

func runFire(width, height int, theme string, clock *cliFrameClock) {
	palette := animations.GetFirePalette(theme)
	fire := animations.NewFireEffect(width, height, palette)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		// Check for user exit
		select {
		case <-quit:
			return
		default:
		}

		fire.Update()
		output := fire.Render()

		fmt.Print("\033[H") // Move cursor to top
		fmt.Print(output)
		os.Stdout.Sync() // Flush output buffer immediately
		clock.wait()
	}
}

func runFireText(width, height int, theme string, file string, clock *cliFrameClock) {
	// Get theme palette for fire
	palette := animations.GetFirePalette(theme)

	// Read text from file or use default MANDIR.txt
	text := readTextFile(file)

	// Create fire-text effect
	fireText := animations.NewFireTextEffect(width, height, palette, text)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		// Check for user exit
		select {
		case <-quit:
			return
		default:
		}

		fireText.Update()
		output := fireText.Render()

		fmt.Print("\033[H") // Move cursor to top
		fmt.Print(output)
		os.Stdout.Sync() // Flush output buffer immediately
		clock.wait()
	}
}

func runMatrix(width, height int, theme string, clock *cliFrameClock) {
	palette := animations.GetMatrixPalette(theme)
	matrix := animations.NewMatrixEffect(width, height, palette)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		// Check for user exit
		select {
		case <-quit:
			return
		default:
		}

		matrix.Update()
		output := matrix.Render()

		fmt.Print("\033[H") // Move cursor to top
		fmt.Print(output)
		os.Stdout.Sync() // Flush output buffer immediately
		clock.wait()
	}
}

func runMatrixArt(width, height int, theme string, file string, clock *cliFrameClock) {
	// Get theme palette for matrix
	palette := animations.GetMatrixPalette(theme)

	// Read text from file or use default MANDIR.txt
	text := readTextFile(file)

	// Create matrix-art effect
	matrixArt := animations.NewMatrixArtEffect(width, height, palette, text)
	updatesPerFrame := 1
	if clock.nominalFrames() > 0 {
		updatesPerFrame = animationUpdatesPerFrame(matrixArt.CompletionFrames(), clock.nominalFrames())
	}

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		// Check for user exit
		select {
		case <-quit:
			return
		default:
		}

		updates := updatesPerFrame
		if matrixArt.IsComplete() {
			updates = 1
		}
		for i := 0; i < updates; i++ {
			matrixArt.Update()
			if matrixArt.IsComplete() {
				break
			}
		}
		output := matrixArt.Render()

		fmt.Print("\033[H")
		fmt.Print(output)
		os.Stdout.Sync() // Flush output buffer immediately
		clock.wait()
	}
}

func runFireworks(width, height int, theme string, clock *cliFrameClock) {
	palette := animations.GetFireworksPalette(theme)
	fireworks := animations.NewFireworksEffect(width, height, palette)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		// Check for user exit
		select {
		case <-quit:
			return
		default:
		}

		fireworks.Update()
		output := fireworks.Render()

		fmt.Print("\033[H")
		fmt.Print(output)
		os.Stdout.Sync() // Flush output buffer immediately
		clock.wait()
	}
}

func runRain(width, height int, theme string, clock *cliFrameClock) {
	palette := animations.GetRainPalette(theme)
	rain := animations.NewRainEffect(width, height, palette)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		// Check for user exit
		select {
		case <-quit:
			return
		default:
		}

		rain.Update()
		output := rain.Render()

		fmt.Print("\033[H")
		fmt.Print(output)
		os.Stdout.Sync() // Flush output buffer immediately
		clock.wait()
	}
}

func runRainArt(width, height int, theme string, file string, clock *cliFrameClock) {
	// Get theme palette for rain
	palette := animations.GetRainPalette(theme)

	// Read text from file or use default MANDIR.txt
	text := readTextFile(file)

	// Create rain-art effect
	rainArt := animations.NewRainArtEffect(width, height, palette, text)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		// Check for user exit
		select {
		case <-quit:
			return
		default:
		}

		rainArt.Update()
		output := rainArt.Render()

		fmt.Print("\033[H")
		fmt.Print(output)
		os.Stdout.Sync() // Flush output buffer immediately
		clock.wait()
	}
}

func runPour(width, height int, theme string, file string, clock *cliFrameClock) {
	// Get theme colors for pour effect
	var gradientStops []string

	gradientStops = animations.GetGradientStops(theme)

	// Same asset search as fire-text, including installed share paths.
	text := presentTextFile(effectFileText("pour", file))

	// Don't wrap text - ASCII art needs to be preserved as-is
	// The pour effect will handle centering

	// Create pour effect with sample text centered in terminal
	config := animations.PourConfig{
		Width:                  width,
		Height:                 height,
		Text:                   text,
		PourDirection:          "down",
		PourSpeed:              3,
		MovementSpeed:          0.2,
		EasingFunction:         "easeIn", // Options: "easeIn", "easeOut", "easeInOut"
		Gap:                    1,
		StartingColor:          "#ffffff",
		FinalGradientStops:     gradientStops,
		FinalGradientSteps:     12,
		FinalGradientFrames:    5,
		FinalGradientDirection: "horizontal",
		Auto:                   false, // CLI uses full terminal width/height
		Display:                false, // CLI loops continuously
		HoldFrames:             100,   // ~5 seconds at 20fps
	}

	pour := animations.NewPourEffect(config)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		// Check for user exit
		select {
		case <-quit:
			return
		default:
		}

		pour.Update()
		output := pour.Render()

		fmt.Print("\033[H")
		fmt.Print(output)
		os.Stdout.Sync() // Flush output buffer immediately
		clock.wait()
	}
}

func runDecrypt(width, height int, theme, file string, clock *cliFrameClock) {
	palette := animations.GetFirePalette(theme)
	text := readTextFile(file)
	effect := animations.NewDecryptEffect(animations.DecryptConfig{
		Width: width, Height: height, Text: text,
		Palette: palette, CiphertextColors: palette,
		FinalGradientStops: palette, FinalGradientDirection: "horizontal", TypingSpeed: 1,
	})
	runAnimation(effect, clock)
}

func runPrint(width, height int, theme string, file string, clock *cliFrameClock) {
	// Get theme colors for print effect
	var gradientStops []string

	gradientStops = animations.GetPrintGradientStops(theme)

	// Same asset search as fire-text, including installed share paths.
	text := presentTextFile(effectFileText("print", file))

	// Don't wrap text - ASCII art needs to be preserved as-is
	// The print effect will handle centering

	// Create print effect configuration
	config := animations.PrintConfig{
		Width:           width,
		Height:          height,
		Text:            text,
		FramesPerChar:   1, // Print every frame for smooth animation
		PrintSpeed:      2, // 2 characters per update
		PrintHeadSymbol: "█",
		TrailSymbols:    []string{"░", "▒", "▓"},
		GradientStops:   gradientStops,
		Auto:            false, // CLI uses full terminal width/height
		Display:         false, // CLI loops continuously
		HoldFrames:      100,   // ~5 seconds at 20fps
	}

	print := animations.NewPrintEffect(config)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		// Check for user exit
		select {
		case <-quit:
			return
		default:
		}

		print.Update()
		output := print.Render()

		fmt.Print("\033[H")
		fmt.Print(output)
		os.Stdout.Sync() // Flush output buffer immediately
		clock.wait()
	}
}

func runBeams(width, height int, theme string, clock *cliFrameClock) {
	// Get theme colors for beams background effect
	var beamGradientStops []string
	var finalGradientStops []string

	beamGradientStops = animations.GetBeamGradientStops(theme)
	finalGradientStops = animations.GetBeamFinalGradientStops(theme)

	// Create beams background effect configuration
	config := animations.BeamsConfig{
		Width:                width,
		Height:               height,
		BeamRowSymbols:       []rune{'▂', '▁', '_'},
		BeamColumnSymbols:    []rune{'▌', '▍', '▎', '▏'},
		BeamDelay:            2,
		BeamRowSpeedRange:    [2]int{20, 80},
		BeamColumnSpeedRange: [2]int{15, 30},
		BeamGradientStops:    beamGradientStops,
		BeamGradientSteps:    5,
		BeamGradientFrames:   1,
		FinalGradientStops:   finalGradientStops,
		FinalGradientSteps:   8,
		FinalGradientFrames:  1,
		FinalWipeSpeed:       3,
	}

	beams := animations.NewBeamsEffect(config)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		// Check for user exit
		select {
		case <-quit:
			return
		default:
		}

		beams.Update()
		output := beams.Render()

		fmt.Print("\033[H")
		fmt.Print(output)
		os.Stdout.Sync() // Flush output buffer immediately
		clock.wait()
	}
}

func runBeamText(width, height int, theme string, file string, auto bool, display bool, clock *cliFrameClock) {
	// Get theme colors for beam text effect
	var beamGradientStops []string
	var finalGradientStops []string

	beamGradientStops = animations.GetBeamGradientStops(theme)
	finalGradientStops = animations.GetBeamFinalGradientStops(theme)

	// Read text from file
	text := readTextFile(file)
	if text == "" {
		exitWithError("beam-text effect requires non-empty text (-file)")
	}

	// Don't wrap text - ASCII art needs to be preserved as-is
	// The beam-text effect will handle sizing based on auto flag

	// Create beam text effect configuration
	config := animations.BeamTextConfig{
		Width:                width,
		Height:               height,
		Text:                 text,
		Auto:                 auto,
		Display:              display,
		BeamRowSymbols:       []rune{'▂', '▁', '_'},
		BeamColumnSymbols:    []rune{'▌', '▍', '▎', '▏'},
		BeamDelay:            2,
		BeamRowSpeedRange:    [2]int{20, 80},
		BeamColumnSpeedRange: [2]int{15, 30},
		BeamGradientStops:    beamGradientStops,
		BeamGradientSteps:    5,
		BeamGradientFrames:   1,
		FinalGradientStops:   finalGradientStops,
		FinalGradientSteps:   8,
		FinalGradientFrames:  1,
		FinalWipeSpeed:       3,
	}

	beamText := animations.NewBeamTextEffect(config)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	updatesPerFrame := 1
	if display && clock.nominalFrames() > 0 {
		updatesPerFrame = animationUpdatesPerFrame(beamText.CompletionFrames(), clock.nominalFrames())
	}

	for clock.running() {
		// Check for user exit
		select {
		case <-quit:
			return
		default:
		}

		beamText.Update()
		for i := 1; i < updatesPerFrame; i++ {
			beamText.UpdateText()
		}
		output := beamText.Render()

		fmt.Print("\033[H")
		fmt.Print(output)
		os.Stdout.Sync() // Flush output buffer immediately
		clock.wait()
	}
}

func animationUpdatesPerFrame(completionFrames, runFrames int) int {
	if completionFrames <= 0 || runFrames <= 0 {
		return 1
	}

	revealFrames := (runFrames/10)*9 + (runFrames%10)*9/10
	if revealFrames < 1 {
		return 1 + (completionFrames-1)/runFrames
	}
	return 1 + (completionFrames-1)/revealFrames
}

func runRingText(width, height int, theme string, file string, clock *cliFrameClock) {
	// Get theme colors for ring text effect
	var ringColors []string
	var finalGradientStops []string

	ringColors = animations.GetRingColors(theme)
	finalGradientStops = animations.GetRingFinalGradientStops(theme)

	// Read text from file or use default MANDIR.txt
	text := readTextFile(file)

	// Create ring text effect configuration (TTE-like parameters with theme-sensitive gradients)
	config := animations.RingTextConfig{
		Width:               width,
		Height:              height,
		Text:                text,
		RingColors:          ringColors,
		RingGap:             0.1,                      // Like TTE default
		SpinSpeedRange:      [2]float64{0.025, 0.075}, // Min-max range like TTE (0.25-1.0 mapped to radians)
		SpinDuration:        200,                      // Frames per spin rotation
		DisperseDuration:    200,                      // Frames in dispersed state
		SpinDisperseCycles:  3,                        // 3 cycles like TTE default
		TransitionFrames:    60,                       // Transition between states (reduced for faster animation)
		StaticFrames:        30,                       // Initial static display (reduced to start ring animation sooner)
		FinalGradientStops:  finalGradientStops,
		FinalGradientSteps:  12,
		StaticGradientStops: ringColors,                    // Use ring colors for static gradient
		StaticGradientDir:   animations.GradientHorizontal, // Left-to-right gradient
	}

	ringText := animations.NewRingTextEffect(config)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		// Check for user exit
		select {
		case <-quit:
			return
		default:
		}

		ringText.Update()
		output := ringText.Render()

		fmt.Print("\033[H")
		fmt.Print(output)
		os.Stdout.Sync() // Flush output buffer immediately
		clock.wait()
	}
}

func runBlackhole(width, height int, theme string, file string, clock *cliFrameClock) {
	// Get theme colors for blackhole effect
	var starColors []string
	var blackholeColor string

	starColors, blackholeColor = animations.GetBlackholePalette(theme)

	// Empty -file keeps particle mode. A provided file uses the shared asset search.
	text := presentTextFile(effectFileText("blackhole", file))

	// Create blackhole effect configuration
	config := animations.BlackholeConfig{
		Width:               width,
		Height:              height,
		Text:                text,
		BlackholeColor:      blackholeColor,
		StarColors:          starColors,
		FinalGradientStops:  starColors, // Use same gradient as start
		FinalGradientSteps:  12,
		FinalGradientDir:    animations.GradientHorizontal, // Match start direction
		StaticGradientStops: starColors,
		StaticGradientDir:   animations.GradientHorizontal,
		FormingFrames:       10,
		ConsumingFrames:     60,
		CollapsingFrames:    50,
		ExplodingFrames:     100,
		ReturningFrames:     120,
		StaticFrames:        30,
	}

	blackhole := animations.NewBlackholeEffect(config)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		// Check for user exit
		select {
		case <-quit:
			return
		default:
		}

		blackhole.Update()
		output := blackhole.Render()

		fmt.Print("\033[H")
		fmt.Print(output)
		os.Stdout.Sync() // Flush output buffer immediately
		clock.wait()
	}
}

func runAquarium(width, height int, theme string, clock *cliFrameClock) {
	// Theme-specific colors for aquarium
	var fishColors []string
	var waterColors []string
	var seaweedColors []string
	var bubbleColor string
	var diverColor string
	var boatColor string
	var mermaidColor string
	var anchorColor string

	fishColors, waterColors, seaweedColors, bubbleColor, diverColor, boatColor, mermaidColor, anchorColor = animations.GetAquariumPalette(theme)

	config := animations.AquariumConfig{
		Width:         width,
		Height:        height,
		FishColors:    fishColors,
		WaterColors:   waterColors,
		SeaweedColors: seaweedColors,
		BubbleColor:   bubbleColor,
		DiverColor:    diverColor,
		BoatColor:     boatColor,
		MermaidColor:  mermaidColor,
		AnchorColor:   anchorColor,
	}

	aquarium := animations.NewAquariumEffect(config)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		// Check for user exit
		select {
		case <-quit:
			return
		default:
		}

		aquarium.Update()
		output := aquarium.Render()

		fmt.Print("[H")
		fmt.Print(output)
		clock.wait()
	}
}

func runSonar(width, height int, theme string, clock *cliFrameClock) {
	palette := animations.GetSkullPalette(theme)
	sonar := animations.NewSonarEffect(width, height, palette, theme)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		select {
		case <-quit:
			return
		default:
		}

		sonar.Update()
		output := sonar.Render()

		fmt.Print("\033[H")
		fmt.Print(output)
		os.Stdout.Sync()
		clock.wait()
	}
}

func runCracktro(width, height int, theme string, clock *cliFrameClock) {
	palette := animations.GetCracktroPalette(theme)
	cracktro := animations.NewCracktroEffect(width, height, palette, theme)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		select {
		case <-quit:
			return
		default:
		}

		cracktro.Update()
		output := cracktro.Render()

		fmt.Print("\033[H")
		fmt.Print(output)
		os.Stdout.Sync()
		clock.wait()
	}
}

func runSkull(width, height int, theme string, clock *cliFrameClock) {
	palette := animations.GetSkullPalette(theme)
	skull := animations.NewSkullEffect(width, height, palette, theme)

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		select {
		case <-quit:
			return
		default:
		}

		skull.Update()
		output := skull.Render()

		fmt.Print("\033[H")
		fmt.Print(output)
		os.Stdout.Sync()
		clock.wait()
	}
}

func runLogoSpin(width, height int, theme, shape string, clock *cliFrameClock) {
	palette := animations.GetLogoPalette(theme)
	logo := animations.NewLogoSpinEffect(animations.LogoSpinConfig{
		Width:   width,
		Height:  height,
		Shape:   shape,
		Palette: palette,
		Theme:   theme,
	})
	runAnimation(logo, clock)
}

func runAnimation(animation animations.Animation, clock *cliFrameClock) {

	quit, stopInterrupt := setupKeyboardInterrupt()
	defer stopInterrupt()

	for clock.running() {
		select {
		case <-quit:
			return
		default:
		}

		if elapsed, ok := animation.(interface{ UpdateElapsed(time.Duration) }); ok {
			elapsed.UpdateElapsed(clock.elapsed())
		} else {
			animation.Update()
		}
		termcell.Apply(int(os.Stdout.Fd()), animation)
		output := animation.Render()

		fmt.Print("\033[H")
		fmt.Print(output)
		os.Stdout.Sync()
		clock.wait()
	}
}

// readAK47Artwork keeps the existing asset search order, but bounds file reads
// and reports an invalid selection instead of substituting different artwork.
func readAK47Artwork(file string) (string, error) {
	if file == "" {
		file = "MANDIR.txt"
	}
	text, err := artfile.Read(file)
	if err == nil || !os.IsNotExist(err) || filepath.Base(file) != file {
		return text, err
	}
	exe, _ := os.Executable()
	for _, path := range assetSearchPaths(file, os.Getenv("HOME"), filepath.Dir(exe)) {
		text, err = artfile.Read(path)
		if err == nil || !os.IsNotExist(err) {
			return text, err
		}
	}
	return "", err
}
