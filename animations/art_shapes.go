package animations

import (
	"embed"
	"encoding/binary"
	"path"
	"strings"
)

// artShapeFS holds the baked shape files produced by tools/gen_art_shapes.py.
//
//go:embed models/shape-*.bin
var artShapeFS embed.FS

// artShapes holds artwork-derived logo shapes, decoded once at start-up.
// Coordinates are in braille dot units; see logoStroke.
var artShapes = loadArtShapes()

const (
	artShapeMagic  = "MSHP"
	artShapeHeader = 8  // magic + uint32 count
	artShapeStride = 16 // four int32
)

func loadArtShapes() map[string][]logoStroke {
	entries, err := artShapeFS.ReadDir("models")
	if err != nil {
		return map[string][]logoStroke{}
	}
	shapes := make(map[string][]logoStroke, len(entries))
	for _, entry := range entries {
		name := entry.Name()
		if !strings.HasPrefix(name, "shape-") || !strings.HasSuffix(name, ".bin") {
			continue
		}
		data, err := artShapeFS.ReadFile(path.Join("models", name))
		if err != nil || len(data) < artShapeHeader || string(data[:4]) != artShapeMagic {
			continue
		}
		count := int(binary.LittleEndian.Uint32(data[4:artShapeHeader]))
		if count > (len(data)-artShapeHeader)/artShapeStride {
			continue // truncated file: refuse the whole shape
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
		key := strings.TrimSuffix(strings.TrimPrefix(name, "shape-"), ".bin")
		shapes[key] = strokes
	}
	return shapes
}
