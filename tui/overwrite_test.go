package tui

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	tea "github.com/charmbracelet/bubbletea"
)

// A collision has to reach the user as a question, and answering it has to be
// the thing that replaces the file.
func TestSaveFileConfirmsBeforeReplacing(t *testing.T) {
	tmpHome := t.TempDir()
	t.Setenv("HOME", tmpHome)
	t.Setenv("XDG_DATA_HOME", "")
	assetsDir := filepath.Join(tmpHome, ".local", "share", "mandir", "assets")
	if err := os.MkdirAll(assetsDir, 0o700); err != nil {
		t.Fatalf("mkdir walls: %v", err)
	}
	artPath := filepath.Join(assetsDir, "art.txt")
	if err := os.WriteFile(artPath, []byte("original"), 0o600); err != nil {
		t.Fatalf("seed: %v", err)
	}

	m := NewModel()
	m.editorMode = true
	m.showSavePrompt = true
	m.textarea.SetValue("replacement")
	m.filenameInput.SetValue("art.txt")

	asked, _ := m.saveFile()
	if !asked.confirmOverwrite {
		t.Fatal("collision did not raise a confirmation")
	}
	if asked.saveError != "" {
		t.Fatalf("collision reported as an error: %s", asked.saveError)
	}
	if got, _ := os.ReadFile(artPath); string(got) != "original" {
		t.Fatalf("file replaced before confirmation: %q", got)
	}
	if out := asked.renderSavePrompt(); !strings.Contains(out, artPath) {
		t.Fatalf("prompt does not name the destination:\n%s", out)
	}

	keptAny, _ := asked.handleEditorKeyPress(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{'n'}})
	kept := keptAny.(Model)
	if kept.confirmOverwrite || kept.overwrite {
		t.Fatal("declining left the confirmation armed")
	}
	if got, _ := os.ReadFile(artPath); string(got) != "original" {
		t.Fatalf("declining replaced the file: %q", got)
	}

	replacedAny, _ := asked.handleEditorKeyPress(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{'y'}})
	replaced := replacedAny.(Model)
	if got, _ := os.ReadFile(artPath); string(got) != "replacement" {
		t.Fatalf("confirming did not replace the file: %q", got)
	}
	if replaced.confirmOverwrite || replaced.overwrite {
		t.Fatal("confirming left the confirmation armed")
	}
}

// The save prompt names the directory it will actually write to.
func TestSavePromptNamesItsDestination(t *testing.T) {
	t.Setenv("HOME", t.TempDir())
	t.Setenv("XDG_DATA_HOME", "")

	m := NewModel()
	m.width = 80
	m.showSavePrompt = true

	if got, want := m.renderSavePrompt(), exportDirLabel(); !strings.Contains(got, want) {
		t.Errorf("mandir prompt does not name %q:\n%s", want, got)
	}
}

// A banner taller than the terminal has to be clipped, not scrolled off screen.
func TestBitPreviewIsClippedToFit(t *testing.T) {
	m := NewModel()
	m.width = 80
	m.height = 30
	m.bitPreviewLines = make([]string, 200)
	for i := range m.bitPreviewLines {
		m.bitPreviewLines[i] = "line"
	}

	out := m.renderBitEditorView()
	lines := strings.Split(out, "\n")
	if len(lines) > m.height {
		t.Fatalf("editor rendered %d rows for a %d row terminal", len(lines), m.height)
	}
	if !strings.Contains(out, "earlier rows hidden") {
		t.Error("clipped preview does not say rows were hidden")
	}
	// The notice is the first thing in the frame, and the tail of the banner
	// follows it: the rows being kept are the last ones, not the first.  The
	// frame pads every row, so compare on the text each row starts with.
	frame := []string{}
	for _, row := range strings.Split(out, "\n") {
		if !strings.Contains(row, "│") {
			continue
		}
		frame = append(frame, strings.TrimSpace(strings.Trim(strings.TrimSpace(row), "│")))
	}
	notice := -1
	for i, text := range frame {
		if strings.Contains(text, "earlier rows hidden") {
			notice = i
			break
		}
	}
	if notice < 0 {
		t.Fatalf("no notice row in frame: %q", frame)
	}
	if notice+2 >= len(frame) || frame[notice+1] != "line" || frame[notice+2] != "line" {
		t.Errorf("preview did not keep the banner tail after the notice: %q", frame[notice:])
	}
}

// assetsTestHome points HOME at a throwaway dir and seeds the assets folder.
// after it has written the art, which is the state that used to leave an
// approved overwrite armed.
// assetsTestHome seeds art files in the assets save directory and returns it.
func assetsTestHome(t *testing.T, names ...string) string {
	t.Helper()
	home := t.TempDir()
	t.Setenv("HOME", home)
	t.Setenv("XDG_DATA_HOME", "")
	dir := filepath.Join(home, ".local", "share", "mandir", "assets")
	if err := os.MkdirAll(dir, 0o700); err != nil {
		t.Fatalf("mkdir assets: %v", err)
	}
	for _, name := range names {
		if err := os.WriteFile(filepath.Join(dir, name), []byte("OLD-"+name), 0o600); err != nil {
			t.Fatalf("seed %s: %v", name, err)
		}
	}
	return dir
}

// A confirmation buys exactly one write.  If that write fails, the next save
// must ask again rather than silently replacing a different file.
func TestOverwriteApprovalIsSingleUse(t *testing.T) {
	assetsDir := assetsTestHome(t, "a.txt", "b.txt")

	m := NewModel()
	m.editorMode = true
	m.showSavePrompt = true
	m.textarea.SetValue("NEW")
	m.filenameInput.SetValue("a.txt")

	asked, _ := m.saveFile()
	if !asked.confirmOverwrite {
		t.Fatal("collision did not raise a confirmation")
	}

	// Confirming writes a.txt and then fails to update the config; the
	// approval must be spent either way.
	confirmedAny, _ := asked.handleEditorKeyPress(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{'y'}})
	confirmed := confirmedAny.(Model)
	if confirmed.saveError != "" {
		t.Fatalf("save failed: %s", confirmed.saveError)
	}
	if got, _ := os.ReadFile(filepath.Join(assetsDir, "a.txt")); string(got) != "NEW" {
		t.Fatalf("a.txt = %q, want NEW", got)
	}
	if confirmed.overwrite || confirmed.overwritePath != "" {
		t.Fatalf("approval survived the failed save: overwrite=%v path=%q", confirmed.overwrite, confirmed.overwritePath)
	}

	// Saving another existing file has to prompt again and leave it alone.
	confirmed.textarea.SetValue("NEW")
	confirmed.filenameInput.SetValue("b.txt")
	askedAgain, _ := confirmed.saveFile()
	if !askedAgain.confirmOverwrite {
		t.Fatal("second save did not ask before replacing b.txt")
	}
	if got, _ := os.ReadFile(filepath.Join(assetsDir, "b.txt")); string(got) != "OLD-b.txt" {
		t.Fatalf("b.txt was replaced without approval: %q", got)
	}
}

// TestBitOverwriteApprovalIsSingleUse mirrors the custom-editor case through
// the BIT editor's own save path.
func TestBitOverwriteApprovalIsSingleUse(t *testing.T) {
	assetsDir := assetsTestHome(t, "a.txt", "b.txt")

	m := NewModel()
	m.bitEditorMode = true
	m.showSavePrompt = true
	m.bitCurrentFont = bannerFont()
	m.bitTextInput.SetValue("HI")
	m.bitScale = 1
	m = m.updateBitPreview()
	m.filenameInput.SetValue("a.txt")

	asked, _ := m.saveBitArt()
	if !asked.confirmOverwrite {
		t.Fatal("collision did not raise a confirmation")
	}

	confirmedAny, _ := asked.handleBitEditorKeyPress(bitKey('y'))
	confirmed := confirmedAny.(Model)
	if confirmed.saveError != "" {
		t.Fatalf("save failed: %s", confirmed.saveError)
	}
	if confirmed.overwrite || confirmed.overwritePath != "" {
		t.Fatalf("approval survived the failed save: overwrite=%v path=%q", confirmed.overwrite, confirmed.overwritePath)
	}

	confirmed.bitTextInput.SetValue("HI")
	confirmed = confirmed.updateBitPreview()
	confirmed.filenameInput.SetValue("b.txt")
	askedAgain, _ := confirmed.saveBitArt()
	if !askedAgain.confirmOverwrite {
		t.Fatal("second save did not ask before replacing b.txt")
	}
	if got, _ := os.ReadFile(filepath.Join(assetsDir, "b.txt")); string(got) != "OLD-b.txt" {
		t.Fatalf("b.txt was replaced without approval: %q", got)
	}
}

// Esc from the save prompt clears every trace of an armed overwrite, so the
// next save cannot skip the collision check.
func TestSavePromptEscDisarmsOverwrite(t *testing.T) {
	assetsDir := assetsTestHome(t, "b.txt")
	artPath := filepath.Join(assetsDir, "b.txt")

	m := NewModel()
	m.editorMode = true
	m.showSavePrompt = true
	m.textarea.SetValue("NEW")
	m.filenameInput.SetValue("b.txt")
	m.overwrite = true
	m.overwritePath = artPath
	m.saveError = "boom"

	escapedAny, _ := m.handleEditorKeyPress(tea.KeyMsg{Type: tea.KeyEsc})
	escaped := escapedAny.(Model)
	if escaped.overwrite || escaped.overwritePath != "" || escaped.confirmOverwrite || escaped.saveError != "" {
		t.Fatalf("Esc left overwrite state armed: overwrite=%v path=%q confirm=%v err=%q",
			escaped.overwrite, escaped.overwritePath, escaped.confirmOverwrite, escaped.saveError)
	}

	escaped.showSavePrompt = true
	escaped.filenameInput.SetValue("b.txt")
	asked, _ := escaped.saveFile()
	if !asked.confirmOverwrite {
		t.Fatal("save after Esc did not ask before replacing b.txt")
	}
	if got, _ := os.ReadFile(artPath); string(got) != "OLD-b.txt" {
		t.Fatalf("b.txt was replaced after Esc: %q", got)
	}
}

// TestBitSavePromptEscDisarmsOverwrite is the BIT editor's Esc branch.
func TestBitSavePromptEscDisarmsOverwrite(t *testing.T) {
	assetsDir := assetsTestHome(t, "b.txt")
	artPath := filepath.Join(assetsDir, "b.txt")

	m := NewModel()
	m.bitEditorMode = true
	m.showSavePrompt = true
	m.filenameInput.SetValue("b.txt")
	m.overwrite = true
	m.overwritePath = artPath
	m.saveError = "boom"

	escapedAny, _ := m.handleBitEditorKeyPress(tea.KeyMsg{Type: tea.KeyEsc})
	escaped := escapedAny.(Model)
	if escaped.overwrite || escaped.overwritePath != "" || escaped.confirmOverwrite || escaped.saveError != "" {
		t.Fatalf("Esc left overwrite state armed: overwrite=%v path=%q confirm=%v err=%q",
			escaped.overwrite, escaped.overwritePath, escaped.confirmOverwrite, escaped.saveError)
	}
}
