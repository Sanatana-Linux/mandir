package animations

import (
	"strings"
	"testing"
)

func TestPlateEffectsDecodeEmbeddedShapes(t *testing.T) {
	for _, id := range []string{"om-logo", "trishakti-logo", "kali-yantra", "sanatana-logo"} {
		name, _ := logoShapeName(id)
		if len(artShapes[name]) == 0 {
			t.Errorf("%s: no strokes decoded for shape %q", id, name)
		}
	}
}

func TestPlateEffectConstructorsRenderBraille(t *testing.T) {
	effects := map[string]Animation{
		"om-logo":        NewOmLogoEffect(80, 24, "sanatana-linux"),
		"trishakti-logo": NewTrishaktiLogoEffect(80, 24, "sanatana-linux"),
		"kali-yantra":    NewKaliYantraEffect(80, 24, "sanatana-linux"),
		"sanatana-logo":  NewSanatanaLogoEffect(80, 24, "sanatana-linux"),
	}
	for id, a := range effects {
		for i := 0; i < 40; i++ {
			a.Update()
		}
		out := a.Render()
		if !strings.ContainsFunc(out, func(r rune) bool { return r > 0x2800 && r <= 0x28FF }) {
			t.Errorf("%s: rendered frame has no lit braille cells", id)
		}
	}
}

func TestDecodeArtShapeRejectsTruncatedData(t *testing.T) {
	if _, ok := decodeArtShape([]byte("MSHP\xff\x00\x00\x00")); ok {
		t.Fatal("truncated shape accepted")
	}
	if _, ok := decodeArtShape([]byte("XXXX\x00\x00\x00\x00")); ok {
		t.Fatal("bad magic accepted")
	}
}
