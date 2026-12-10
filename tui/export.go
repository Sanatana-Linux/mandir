package tui

import "strings"

// ExportBitArt joins banner lines into plain art and saves them in the assets
// directory. ANSI codes and trailing alignment padding are stripped first.
func ExportBitArt(filename string, content []string, overwrite bool) error {
	var plain strings.Builder
	for _, line := range content {
		plain.WriteString(strings.TrimRight(stripANSI(line), " "))
		plain.WriteByte('\n')
	}
	if !strings.HasSuffix(filename, ".txt") {
		filename += ".txt"
	}
	return saveToAssets(filename, plain.String(), overwrite)
}
