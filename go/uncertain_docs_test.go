package orthopoly

import (
	"os"
	"strings"
	"testing"
)

// TestUncertaintyDocSectionOrder keeps the plain example before the uncertainty section.
func TestUncertaintyDocSectionOrder(t *testing.T) {
	b, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Skip("standalone module: no repository docs")
	}
	doc := string(b)
	plain := strings.Index(doc, "## Example")
	unc := strings.Index(doc, "## Uncertainty")
	if plain < 0 || unc < plain {
		t.Fatal("the uncertainty section must follow the plain example")
	}
	if strings.Contains(strings.ToLower(doc[:unc]), "uncertain") {
		t.Fatal("text before the uncertainty section mentions uncertainty")
	}
	if !strings.Contains(doc[unc:], "A plain call does not change") {
		t.Fatal("missing statement that plain calls do not change")
	}
}
