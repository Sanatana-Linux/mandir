package animations

// Every palette below is derived from the base16 scheme resolved by
// ThemeScheme. Each effect keeps the slot order its renderer expects; the
// colors themselves come from the scheme's sixteen slots.

// GetFirePalette returns the fire ramp for themeName, background through hottest.
func GetFirePalette(themeName string) []string {
	s := ThemeScheme(themeName)
	return []string{
		s.Background(), // burned out
		s.Surface(),
		s.Muted(),
		s.Red(),
		s.Orange(),
		Mix(s.Yellow(), "#ffff00", 0.35),
		Mix(s.Yellow(), "#ffff00", 0.7), // hottest: yellow, never white
	}
}

// GetDefaultFirePalette returns the classic DOOM-style fire ramp. It is kept
// for callers that want a theme-independent ramp.
func GetDefaultFirePalette() []string {
	return []string{
		"#000000", "#1a0000", "#330000", "#4d0000",
		"#660000", "#7f0000", "#990000", "#b30000",
		"#cc0000", "#e60000", "#ff0000", "#ff1a1a",
		"#ff3333", "#ff4d4d", "#ff6600", "#ff7f00",
		"#ff9900", "#ffb300", "#ffcc00", "#ffe600",
		"#ffff00",
	}
}

// GetMatrixPalette returns the Matrix rain ramp:
// background, shadow, trail, stream head, green, alarm.
func GetMatrixPalette(themeName string) []string {
	s := ThemeScheme(themeName)
	return []string{
		s.Background(),
		s.Surface(),
		s.Muted(),
		s.Cyan(),
		s.Green(),
		s.Red(),
	}
}

// GetParticlePalette returns four particle accents.
func GetParticlePalette(themeName string) []string {
	s := ThemeScheme(themeName)
	return []string{s.Violet(), s.Cyan(), s.Blue(), s.Bright()}
}

// GetRainPalette returns the falling-character colors.
func GetRainPalette(themeName string) []string {
	s := ThemeScheme(themeName)
	return []string{s.Cyan(), s.Green(), s.Blue(), s.Subtle()}
}

// GetFireworksPalette returns one color per shell: the eight accents, red
// through brown.
func GetFireworksPalette(themeName string) []string {
	return ThemeScheme(themeName).Accents()
}

// GetScreensaverPalette returns:
// [background, ascii_primary, ascii_secondary, clock_primary, clock_secondary, date].
func GetScreensaverPalette(themeName string) []string {
	s := ThemeScheme(themeName)
	return []string{
		s.Background(),
		s.Violet(),
		s.Cyan(),
		s.Green(),
		s.Yellow(),
		s.White(),
	}
}

// GetBurnPalette returns:
// indices 0-8 burn progression (white hot to dark ember),
// indices 9-10 smoke colors, index 11 the canvas background.
func GetBurnPalette(themeName string) []string {
	s := ThemeScheme(themeName)
	return []string{
		s.White(), s.Bright(), s.Yellow(), s.Orange(), s.Red(),
		s.Violet(), s.Brown(), s.Muted(), s.Background(),
		s.Subtle(), s.Overlay(), s.Background(),
	}
}

// GetSkullPalette returns
// [base_muted, accent1_dark, accent2_mid, accent3_bright, accent4_brightest, ash1_dark, ash2_darker].
func GetSkullPalette(themeName string) []string {
	s := ThemeScheme(themeName)
	return []string{
		s.Surface(), s.Muted(), s.Blue(), s.Cyan(), s.White(),
		s.Background(), s.Background(),
	}
}

// GetCracktroPalette returns
// [star dim, star mid, star bright, bar primary, bar secondary, wireframe, deep background].
func GetCracktroPalette(themeName string) []string {
	s := ThemeScheme(themeName)
	return []string{
		s.Overlay(), s.Subtle(), s.White(), s.Blue(), s.Cyan(), s.White(),
		s.Background(),
	}
}

// GetLogoPalette returns
// [deep shadow, shadow, mid, lit, highlight, rim accent, background].
func GetLogoPalette(themeName string) []string {
	s := ThemeScheme(themeName)
	return []string{
		s.Background(),            // deep shadow
		s.Shade(s.Violet(), 0.80), // shadow: dark but theme-tinted
		s.Shade(s.Violet(), 0.30), // mid
		s.Shade(s.Blue(), 0.20),   // lit
		s.White(),                 // highlight
		s.Cyan(),                  // rim accent
		s.Background(),            // background
	}
}
