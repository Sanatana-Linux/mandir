package animations

import "encoding/binary"

// artShapes holds artwork-derived logo shapes keyed by baked field name.
// Each plate effect file embeds its own models/shape-*.bin; this table maps
// the names logoShapeName returns to the decoded strokes.
// Coordinates are in braille dot units; see logoStroke.
var artShapes = buildArtShapes(map[string][]byte{
	"om-symbol":           omSymbolShapeData,
	"trishakti-yantra":    trishaktiYantraShapeData,
	"kali-yantra-bw":      kaliYantraShapeData,
	"sanatana-linux-icon": sanatanaIconShapeData,
})

const (
	artShapeMagic  = "MSHP"
	artShapeHeader = 8  // magic + uint32 count
	artShapeStride = 16 // four int32
)

// buildArtShapes decodes each baked shape, skipping malformed data.
func buildArtShapes(raw map[string][]byte) map[string][]logoStroke {
	shapes := make(map[string][]logoStroke, len(raw))
	for name, data := range raw {
		if strokes, ok := decodeArtShape(data); ok {
			shapes[name] = strokes
		}
	}
	return shapes
}

// decodeArtShape parses an MSHP file written by tools/gen_art_shapes.py.
// It rejects a bad magic or a truncated stroke table outright.
func decodeArtShape(data []byte) ([]logoStroke, bool) {
	if len(data) < artShapeHeader || string(data[:4]) != artShapeMagic {
		return nil, false
	}
	count := int(binary.LittleEndian.Uint32(data[4:artShapeHeader]))
	if count > (len(data)-artShapeHeader)/artShapeStride {
		return nil, false
	}
	strokes := make([]logoStroke, 0, count)
	offset := artShapeHeader
	for i := 0; i < count; i++ {
		value := func(at int) float64 {
			return float64(int32(binary.LittleEndian.Uint32(data[offset+at:])))
		}
		strokes = append(strokes, logoStroke{value(0), value(4), value(8), value(12), 1})
		offset += artShapeStride
	}
	return strokes, true
}
