package animations

import _ "embed"

// Trishakti trident plate traced from assets/trishakti-yantra.txt and baked by
// tools/gen_art_shapes.py. See docs/artwork.md.
//
//go:embed models/shape-trishakti-yantra.bin
var trishaktiYantraShapeData []byte

// TrishaktiLogoAnimation spins the Trishakti glyph as a shaded 3D braille plate.
type TrishaktiLogoAnimation struct{ *LogoSpinAnimation }

// NewTrishaktiLogoEffect creates the trishakti-logo plate effect.
func NewTrishaktiLogoEffect(width, height int, theme string) *TrishaktiLogoAnimation {
	return &TrishaktiLogoAnimation{NewLogoSpinEffect(LogoSpinConfig{Width: width, Height: height, Shape: "trishakti-logo", Theme: theme})}
}

var _ Animation = (*TrishaktiLogoAnimation)(nil)
