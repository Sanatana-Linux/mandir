package animations

import _ "embed"

// Sanatana Linux logo (Om in flames) plate traced from assets/sanatana-linux-icon.txt and
// baked by tools/gen_art_shapes.py. See docs/artwork.md.
//
//go:embed models/shape-sanatana-linux-icon.bin
var sanatanaIconShapeData []byte

// SanatanaLogoAnimation spins the Sanatana Linux logo as a shaded 3D braille plate.
type SanatanaLogoAnimation struct{ *LogoSpinAnimation }

// NewSanatanaLogoEffect creates the sanatana-logo plate effect.
func NewSanatanaLogoEffect(width, height int, theme string) *SanatanaLogoAnimation {
	return &SanatanaLogoAnimation{NewLogoSpinEffect(LogoSpinConfig{Width: width, Height: height, Shape: "sanatana-logo", Theme: theme})}
}

var _ Animation = (*SanatanaLogoAnimation)(nil)
