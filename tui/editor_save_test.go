package tui

import (
	"os"
	"path/filepath"
	"testing"
)

func TestSaveFileWritesToAssets(t *testing.T) {
	tmpHome := t.TempDir()
	t.Setenv("HOME", tmpHome)
	t.Setenv("XDG_DATA_HOME", "")
	assetsDir := filepath.Join(tmpHome, "mandir", "assets")
	if err := os.MkdirAll(assetsDir, 0o755); err != nil {
		t.Fatalf("mkdir assets: %v", err)
	}

	const content = "HELLO\nWALL\n"

	t.Run("mandir", func(t *testing.T) {
		m := NewModel()
		m.editorMode = true
		m.showSavePrompt = true
		m.textarea.SetValue(content)
		m.filenameInput.SetValue("custom-assets")

		saved, _ := m.saveFile()
		if saved.saveError != "" {
			t.Fatalf("save error: %s", saved.saveError)
		}

		assetsPath := filepath.Join(assetsDir, "custom-assets.txt")
		got, err := os.ReadFile(assetsPath)
		if err != nil {
			t.Fatalf("assets file: %v", err)
		}
		if string(got) != content {
			t.Fatalf("assets content = %q, want %q", got, content)
		}

		if got, _ := os.ReadFile(filepath.Join(assetsDir, "custom-assets.txt")); string(got) != content {
			t.Fatalf("assets content = %q, want %q", got, content)
		}
	})
}
