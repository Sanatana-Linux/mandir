package animations

import (
	"fmt"
	"strings"
)

// DefaultTheme is used whenever a caller passes an empty or unknown theme.
const DefaultTheme = "sanatana-linux"

// ThemeScheme resolves a base16 scheme by name. Matching is case-insensitive,
// tolerates underscores, and accepts the "base16-" prefix with or without it.
// Unknown names fall back to DefaultTheme.
func ThemeScheme(name string) Base16Scheme {
	key := normalizeThemeName(name)
	for _, scheme := range base16Schemes {
		if scheme.Name == key {
			return scheme
		}
	}
	fallback := base16Schemes[0]
	for _, scheme := range base16Schemes {
		if scheme.Name == DefaultTheme {
			fallback = scheme
			break
		}
	}
	return fallback
}

// normalizeThemeName lowercases a theme name and strips the base16- prefix.
func normalizeThemeName(name string) string {
	key := strings.ToLower(strings.TrimSpace(name))
	key = strings.ReplaceAll(key, "_", "-")
	key = strings.ReplaceAll(key, " ", "-")
	return strings.TrimPrefix(key, "base16-")
}

// Background is base00, the default background.
func (s Base16Scheme) Background() string { return s.Colors[0] }

// Surface is base01, the lighter background.
func (s Base16Scheme) Surface() string { return s.Colors[1] }

// Overlay is base02, the selection background.
func (s Base16Scheme) Overlay() string { return s.Colors[2] }

// Muted is base03, used for comments and invisible elements.
func (s Base16Scheme) Muted() string { return s.Colors[3] }

// Subtle is base04, the light foreground.
func (s Base16Scheme) Subtle() string { return s.Colors[4] }

// Foreground is base05, the default foreground.
func (s Base16Scheme) Foreground() string { return s.Colors[5] }

// Bright is base06, the light accent foreground.
func (s Base16Scheme) Bright() string { return s.Colors[6] }

// White is base07, the brightest foreground.
func (s Base16Scheme) White() string { return s.Colors[7] }

// Red is base08.
func (s Base16Scheme) Red() string { return s.Colors[8] }

// Orange is base09.
func (s Base16Scheme) Orange() string { return s.Colors[9] }

// Yellow is base0A.
func (s Base16Scheme) Yellow() string { return s.Colors[10] }

// Green is base0B.
func (s Base16Scheme) Green() string { return s.Colors[11] }

// Cyan is base0C.
func (s Base16Scheme) Cyan() string { return s.Colors[12] }

// Blue is base0D.
func (s Base16Scheme) Blue() string { return s.Colors[13] }

// Violet is base0E.
func (s Base16Scheme) Violet() string { return s.Colors[14] }

// Brown is base0F.
func (s Base16Scheme) Brown() string { return s.Colors[15] }

// Accents returns the eight accent colors in base16 order, red through brown.
func (s Base16Scheme) Accents() []string { return append([]string(nil), s.Colors[8:]...) }

// GetGradientStops returns three stops for text-pour style gradients.
func GetGradientStops(themeName string) []string {
	s := ThemeScheme(themeName)
	return []string{s.Violet(), s.Blue(), s.White()}
}

// GetPrintGradientStops returns three stops for the print effect.
func GetPrintGradientStops(themeName string) []string {
	s := ThemeScheme(themeName)
	return []string{s.Violet(), s.Blue(), s.Cyan()}
}

// GetBeamGradientStops returns three stops for the beam sweep.
func GetBeamGradientStops(themeName string) []string {
	s := ThemeScheme(themeName)
	return []string{s.White(), s.Cyan(), s.Violet()}
}

// GetBeamFinalGradientStops returns three stops for the settled beam text.
func GetBeamFinalGradientStops(themeName string) []string {
	s := ThemeScheme(themeName)
	return []string{s.Overlay(), s.Cyan(), s.White()}
}

// GetRingColors returns six ring accents.
func GetRingColors(themeName string) []string {
	s := ThemeScheme(themeName)
	return []string{s.Violet(), s.Red(), s.Yellow(), s.Cyan(), s.Green(), s.Orange()}
}

// GetRingFinalGradientStops returns three stops for the revealed ring text.
func GetRingFinalGradientStops(themeName string) []string {
	s := ThemeScheme(themeName)
	return []string{s.Muted(), s.Blue(), s.White()}
}

// GetBlackholePalette returns star accents and the core color.
func GetBlackholePalette(themeName string) ([]string, string) {
	s := ThemeScheme(themeName)
	return []string{s.Cyan(), s.Violet(), s.Green(), s.Blue(), s.Red(), s.Yellow()}, s.White()
}

// GetAquariumPalette returns the aquarium colors for a theme.
func GetAquariumPalette(themeName string) (fish, water, seaweed []string, bubble, diver, boat, mermaid, anchor string) {
	s := ThemeScheme(themeName)
	fish = []string{s.Red(), s.Violet(), s.Cyan(), s.Green(), s.Orange()}
	water = []string{s.Blue(), s.Yellow()}
	seaweed = []string{s.Surface(), s.Green(), s.Cyan()}
	return fish, water, seaweed, s.Cyan(), s.White(), s.Orange(), s.Violet(), s.Muted()
}

// Mix blends two #rrggbb colors, where weight is the share of b (0..1).
// Unparseable input returns a unchanged.
func Mix(a, b string, weight float64) string {
	ar, ag, ab, okA := parseHex(a)
	br, bg, bb, okB := parseHex(b)
	if !okA || !okB {
		return a
	}
	if weight < 0 {
		weight = 0
	}
	if weight > 1 {
		weight = 1
	}
	mix := func(x, y uint8) uint8 {
		return uint8(float64(x) + (float64(y)-float64(x))*weight + .5)
	}
	return "#" + hexPair(mix(ar, br)) + hexPair(mix(ag, bg)) + hexPair(mix(ab, bb))
}

func parseHex(color string) (uint8, uint8, uint8, bool) {
	if len(color) != 7 || color[0] != '#' {
		return 0, 0, 0, false
	}
	var r, g, b uint8
	if _, err := fmt.Sscanf(color[1:], "%02x%02x%02x", &r, &g, &b); err != nil {
		return 0, 0, 0, false
	}
	return r, g, b, true
}

func hexPair(v uint8) string {
	const digits = "0123456789abcdef"
	return string([]byte{digits[v>>4], digits[v&0x0f]})
}

// Shade returns color darkened toward the scheme background by amount (0..1),
// keeping the color's hue so shaded surfaces stay theme-tinted.
func (s Base16Scheme) Shade(color string, amount float64) string {
	return Mix(color, s.Background(), amount)
}

// GetSmokeSymbols returns the glyph set used for burn smoke on a theme.
func GetSmokeSymbols(themeName string) []rune {
	s := ThemeScheme(themeName)
	if s.Foreground() == s.White() {
		return []rune{'▒', '░', '▓'}
	}
	return []rune{'·', '˙', '°'}
}
