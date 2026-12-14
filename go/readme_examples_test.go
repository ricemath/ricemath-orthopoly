package orthopoly

import (
	"fmt"
	"os"
	"os/exec"
	"regexp"
	"strings"
	"testing"
)

// goRun writes one main program into a new folder of the module, runs it and returns its output.
func goRun(t *testing.T, src string) string {
	t.Helper()
	dir, err := os.MkdirTemp(".", "_doccheck")
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if rerr := os.RemoveAll(dir); rerr != nil {
			t.Error(rerr)
		}
	}()
	if err := os.WriteFile(dir+"/main.go", []byte(src), 0o600); err != nil {
		t.Fatal(err)
	}
	out, err := exec.Command("go", "run", "./"+dir).CombinedOutput() //nolint:gosec // dir comes from os.MkdirTemp in this test, not from input
	if err != nil {
		t.Fatalf("go run failed: %v\n%s\n%s", err, out, src)
	}
	return string(out)
}

// TestReadmeExamplesRun runs each go block of README.md that a text block follows
// and compares its output with that text block.
func TestReadmeExamplesRun(t *testing.T) {
	readme := readLocal(t, "README.md")
	pairs := regexp.MustCompile("```go\n([^`]*)```\n\n```text\n([^`]*)```").FindAllStringSubmatch(readme, -1)
	if len(pairs) < 40 {
		t.Fatalf("README.md has %d example pairs, want at least 40", len(pairs))
	}
	var snippets []string
	var wants []string
	for i, p := range pairs {
		if strings.HasPrefix(p[1], "package main") {
			diffLines(t, fmt.Sprintf("README.md program %d output", i), strings.TrimRight(p[2], "\n"),
				strings.TrimRight(goRun(t, p[1]), "\n"))
			continue
		}
		snippets = append(snippets, p[1])
		wants = append(wants, strings.TrimRight(p[2], "\n"))
	}
	var prog strings.Builder
	prog.WriteString("package main\n\nimport (\n\t\"fmt\"\n\n\torthopoly \"ricemath.com/orthopoly\"\n)\n\n")
	var calls strings.Builder
	for i, s := range snippets {
		fmt.Fprintf(&prog, "func ex%d() {\n%s}\n\n", i, s)
		fmt.Fprintf(&calls, "\tfmt.Println(\"=== %d\")\n\tex%d()\n", i, i)
	}
	prog.WriteString("func main() {\n" + calls.String() + "}\n")
	got := regexp.MustCompile(`(?m)^=== \d+\n`).Split(goRun(t, prog.String()), -1)[1:]
	if len(got) != len(wants) {
		t.Fatalf("ran %d examples, want %d", len(got), len(wants))
	}
	for i := range wants {
		diffLines(t, fmt.Sprintf("README.md example %d output", i), wants[i], strings.TrimRight(got[i], "\n"))
	}
}

// TestReadmeHasASectionForEachFunction checks that each public function has its own section.
func TestReadmeHasASectionForEachFunction(t *testing.T) {
	readme := readLocal(t, "README.md")
	for rust := range goPorts() {
		name := ""
		for _, part := range strings.Split(rust, "_") {
			name += strings.ToUpper(part[:1]) + part[1:]
		}
		if !strings.Contains(readme, "\n### `"+name+"`\n") {
			t.Errorf("README.md has no section for %s", name)
		}
	}
}
