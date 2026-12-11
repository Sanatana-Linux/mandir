package animations

import _ "embed"

// Om symbol plate traced from assets/om-symbol.txt and baked by
// tools/gen_art_shapes.py. See docs/artwork.md.
//
//go:embed models/shape-om-symbol.bin
var omSymbolShapeData []byte

// OmLogoAnimation spins the Om symbol as a shaded 3D braille plate.
type OmLogoAnimation struct{ *LogoSpinAnimation }

// NewOmLogoEffect creates the om-logo plate effect.
func NewOmLogoEffect(width, height int, theme string) *OmLogoAnimation {
	return &OmLogoAnimation{NewLogoSpinEffect(LogoSpinConfig{Width: width, Height: height, Shape: "om-logo", Theme: theme})}
}

var _ Animation = (*OmLogoAnimation)(nil)
