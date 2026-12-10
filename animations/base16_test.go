package animations

import (
	"reflect"
	"strconv"
	"strings"
	"testing"
)

// TestBase16ThemeCatalog checks that the theme registry mirrors the bundled
// base16 scheme table and that the default scheme sorts first.
func TestBase16ThemeCatalog(t *testing.T) {
	if len(base16Schemes) < 300 {
		t.Fatalf("expected the full base16 catalogue, got %d schemes", len(base16Schemes))
	}
	names := GetThemeNames()
	if len(names) != len(base16Schemes) {
		t.Fatalf("registry has %d names for %d schemes", len(names), len(base16Schemes))
	}
	if names[0] != DefaultTheme {
		t.Fatalf("first theme is %q, want default %q", names[0], DefaultTheme)
	}
	for _, scheme := range base16Schemes {
		meta := GetThemeMetadata(scheme.Name)
		if meta == nil || meta.Name != scheme.Name {
			t.Fatalf("scheme %q missing from registry", scheme.Name)
		}
		if meta.Description == "" {
			t.Fatalf("scheme %q has no description", scheme.Name)
		}
		for _, color := range scheme.Colors {
			assertHexColor(t, color)
		}
	}
	if got := ThemeScheme(DefaultTheme).Name; got != DefaultTheme {
		t.Fatalf("default scheme resolved to %q", got)
	}
	// The custom scheme this project is themed around must be present verbatim.
	got := ThemeScheme(DefaultTheme)
	if got.Background() != "#0c0c0c" || got.Red() != "#fc618d" {
		t.Fatalf("default scheme = %v, want background #0c0c0c red #fc618d", got.Colors)
	}
}

// TestBase16ThemeNameMatching documents the accepted spellings of a theme name.
func TestBase16ThemeNameMatching(t *testing.T) {
	cases := map[string]string{
		"dracula":        "dracula",
		"Dracula":        "dracula",
		"base16-dracula": "dracula",
		"BASE16-Dracula": "dracula",
		"gruvbox_dark":   "gruvbox-dark",
		"":               DefaultTheme,
		"no-such-scheme": DefaultTheme,
		"   ":            DefaultTheme,
	}
	for input, want := range cases {
		if got := ThemeScheme(input).Name; got != want {
			t.Errorf("ThemeScheme(%q).Name = %q, want %q", input, got, want)
		}
	}
}

// TestBase16Palettes checks every palette getter against every scheme shape.
func TestBase16Palettes(t *testing.T) {
	getters := []struct {
		name string
		get  func(string) []string
		min  int
	}{
		{"fire", GetFirePalette, 7},
		{"matrix", GetMatrixPalette, 6},
		{"particle", GetParticlePalette, 4},
		{"rain", GetRainPalette, 4},
		{"fireworks", GetFireworksPalette, 8},
		{"screensaver", GetScreensaverPalette, 6},
		{"burn", GetBurnPalette, 12},
		{"skull", GetSkullPalette, 7},
		{"cracktro", GetCracktroPalette, 7},
		{"logo", GetLogoPalette, 7},
		{"gradient", GetGradientStops, 3},
		{"print", GetPrintGradientStops, 3},
		{"beam", GetBeamGradientStops, 3},
		{"ring", GetRingColors, 6},
	}
	themes := []string{DefaultTheme, "dracula", "gruvbox-dark-hard", "nord", "catppuccin"}
	for _, theme := range themes {
		for _, getter := range getters {
			palette := getter.get(theme)
			if len(palette) < getter.min {
				t.Fatalf("%s/%s: got %d colors, want at least %d",
					theme, getter.name, len(palette), getter.min)
			}
			for _, color := range palette {
				assertHexColor(t, color)
			}
			if !reflect.DeepEqual(getter.get(strings.ToUpper(theme)), palette) {
				t.Fatalf("%s/%s: case-insensitive lookup changed the palette", theme, getter.name)
			}
			if !reflect.DeepEqual(getter.get("base16-"+theme), palette) {
				t.Fatalf("%s/%s: base16- prefix changed the palette", theme, getter.name)
			}
			// Callers must not be able to mutate the shared scheme data.
			palette[0] = "#000000"
			if reflect.DeepEqual(getter.get(theme), palette) {
				t.Fatalf("%s/%s: palette is not a copy", theme, getter.name)
			}
		}
	}
}

// TestBase16PalettesDifferPerTheme guards against every scheme collapsing onto
// the default by checking two well-separated schemes produce different ramps.
func TestBase16PalettesDifferPerTheme(t *testing.T) {
	if reflect.DeepEqual(GetFirePalette("nord"), GetFirePalette("gruvbox-dark-hard")) {
		t.Fatal("nord and gruvbox-dark-hard share the same fire palette")
	}
	if reflect.DeepEqual(GetMatrixPalette(DefaultTheme), GetMatrixPalette("monokai")) {
		t.Fatal("default and monokai share the same matrix palette")
	}
}

func assertHexColor(t *testing.T, color string) {
	t.Helper()
	if len(color) != 7 || color[0] != '#' {
		t.Fatalf("invalid color %q", color)
	}
	if _, err := strconv.ParseUint(color[1:], 16, 24); err != nil {
		t.Fatalf("invalid color %q: %v", color, err)
	}
}
