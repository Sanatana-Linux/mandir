package animations

import _ "embed"

// Kali yantra plate traced from assets/Kali-Yantra-BW.txt and baked by
// tools/gen_art_shapes.py. See docs/artwork.md.
//
//go:embed models/shape-kali-yantra-bw.bin
var kaliYantraShapeData []byte

// KaliYantraAnimation spins the Kali yantra as a shaded 3D braille plate.
type KaliYantraAnimation struct{ *LogoSpinAnimation }

// NewKaliYantraEffect creates the kali-yantra plate effect.
func NewKaliYantraEffect(width, height int, theme string) *KaliYantraAnimation {
	return &KaliYantraAnimation{NewLogoSpinEffect(LogoSpinConfig{Width: width, Height: height, Shape: "kali-yantra", Theme: theme})}
}

var _ Animation = (*KaliYantraAnimation)(nil)
