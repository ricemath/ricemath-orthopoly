package orthopoly

import (
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// marked returns the code between each docs:start and docs:end line, indentation removed.
func marked(t *testing.T, src string) []string {
	var parts, cur []string
	in := false
	for _, line := range strings.Split(src, "\n") {
		switch s := strings.TrimSpace(line); {
		case s == "// docs:start":
			in, cur = true, cur[:0]
		case s == "// docs:end":
			in = false
			parts = append(parts, strings.Join(cur, "\n"))
		case in:
			cur = append(cur, strings.TrimLeft(line, "\t"))
		}
	}
	if len(parts) != 2 {
		t.Fatalf("want 2 marked parts, got %d", len(parts))
	}
	return parts
}

// outputLines returns the Output comment of the named example without the comment marker.
func outputLines(t *testing.T, src, name string) string {
	_, rest, ok := strings.Cut(src, "func "+name+"()")
	if ok {
		_, rest, ok = strings.Cut(rest, "// Output:")
	}
	if !ok {
		t.Fatalf("no output of %s", name)
	}
	rest, _, _ = strings.Cut(rest, "\n}")
	lines := strings.Split(rest, "\n")[1:]
	out := make([]string, 0, len(lines))
	for _, line := range lines {
		out = append(out, strings.TrimSpace(strings.TrimPrefix(strings.TrimSpace(line), "//")))
	}
	return strings.Join(out, "\n")
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := repoFile(t, "docs/go.md")
	ex, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	blocks := regexp.MustCompile("(?s)```go\n(.*?)```").FindAllStringSubmatch(string(doc), -1)
	for _, part := range marked(t, string(ex)) {
		found := false
		for _, b := range blocks {
			found = found || strings.Contains(b[1], part)
		}
		if !found {
			t.Errorf("no go block of docs/go.md holds this code:\n%s", part)
		}
	}
	_, text, ok := strings.Cut(string(doc), "<!-- expected output of go/example_test.go -->\n")
	m := regexp.MustCompile("(?s)^```text\n(.*?)```").FindStringSubmatch(text)
	if !ok || m == nil {
		t.Fatal("docs/go.md has no text block after the marker line")
	}
	want := outputLines(t, string(ex), "ExampleGaussLegendre") + "\n" + outputLines(t, string(ex), "Example_errors")
	diffLines(t, "docs/go.md output", strings.TrimRight(m[1], "\n"), want)
}

// diffLines reports each line where have differs from want.
func diffLines(t *testing.T, label, have, want string) {
	t.Helper()
	h, w := strings.Split(have, "\n"), strings.Split(want, "\n")
	for i := 0; i < max(len(h), len(w)); i++ {
		g, x := "<missing>", "<missing>"
		if i < len(h) {
			g = h[i]
		}
		if i < len(w) {
			x = w[i]
		}
		if g != x {
			t.Errorf("%s line %d: has %q, want %q", label, i+1, g, x)
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := repoFile(t, "docs/go.md")
	names := strings.Fields(`ChebyshevT ChebyshevTAll ChebyshevTWithDerivative ChebyshevU ChebyshevUAll
ChebyshevUWithDerivative LegendreP LegendrePAll LegendrePWithDerivative Lanczos Stieltjes GaussChebyshevT
GaussChebyshevU GaussGegenbauer GaussGenLaguerre GaussHermite GaussHermiteE GaussJacobi GaussLaguerre
GaussLegendre GaussLobattoLegendre GaussRadauLegendre GegenbauerC GegenbauerCAll GegenbauerCWithDerivative
GaussFromRecurrence HermiteH HermiteHAll HermiteHWithDerivative HermiteHe HermiteHeAll HermiteHeWithDerivative
JacobiP JacobiPAll JacobiPWithDerivative GenLaguerreL GenLaguerreLAll GenLaguerreLWithDerivative LaguerreL
LaguerreLAll LaguerreLWithDerivative RecurrenceCoefficients RecurrenceTable ChebyshevSeries LegendreSeries`)
	if len(names) != 45 || len(goPorts()) != 45 {
		t.Fatalf("want 45 routines, got %d names and %d ports", len(names), len(goPorts()))
	}
	for _, name := range names {
		if !regexp.MustCompile(`\b` + name + `\b`).Match(doc) {
			t.Errorf("docs/go.md does not name %s", name)
		}
	}
}

// readLocal reads a file of the module folder.
func readLocal(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestReadmeHasSectionsInOrder(t *testing.T) {
	readme := readLocal(t, "README.md")
	pos := 0
	for _, h := range []string{
		"# orthopoly, for Go\n", "**Languages:**", "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/orthopoly.svg)](https://pkg.go.dev/ricemath.com/orthopoly)",
		"## Install\n", "## Quick start\n", "## Functions\n", "## Errors\n", "## Number types\n", "## Accuracy\n",
		"## Release notes\n", "## Help\n", "## Technical notes\n", "<!-- user-page -->",
	} {
		i := strings.Index(readme[pos:], h)
		if i < 0 {
			t.Fatalf("README.md has no %q after byte %d", h, pos)
		}
		pos += i + len(h)
	}
}

func TestReadmeExampleIsTheFirstMarkedExample(t *testing.T) {
	readme := readLocal(t, "README.md")
	ex := readLocal(t, "example_test.go")
	_, quick, _ := strings.Cut(readme, "\n## Quick start\n")
	m := regexp.MustCompile("(?s)```go\n(.*?)```\n\n```text\n(.*?)```").FindStringSubmatch(quick)
	if m == nil {
		t.Fatal("README.md has no go block and text block")
	}
	_, code, ok := strings.Cut(m[1], "func main() {\n")
	if !ok {
		t.Fatal("README.md go block has no func main")
	}
	code = strings.TrimSuffix(strings.TrimRight(code, "\n"), "\n}")
	lines := strings.Split(code, "\n")
	body := make([]string, 0, len(lines))
	for _, line := range lines {
		body = append(body, strings.TrimLeft(line, "\t"))
	}
	if got, want := strings.Join(body, "\n"), marked(t, ex)[0]; got != want {
		t.Errorf("README.md go block differs from the first marked example:\n%s\nwant:\n%s", got, want)
	}
	diffLines(t, "README.md output", strings.TrimRight(m[2], "\n"), outputLines(t, ex, "ExampleGaussLegendre"))
}

func TestDocLinksResolve(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readLocal(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if strings.Contains(target, ":") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, target)
				continue
			}
			if _, err := os.Stat(strings.SplitN(target, "#", 2)[0]); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestChangelogTopVersionIsVersion(t *testing.T) {
	log := readLocal(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("top version of CHANGELOG.md is %v, want %s", m, Version)
	}
	if !strings.Contains(log, "go/v<version>") {
		t.Error("CHANGELOG.md does not name the tag form go/v<version>")
	}
}

func TestNoReplaceLineInModuleFolder(t *testing.T) {
	old := "github.com/ricemath/ricemath-orthopoly" + "-rust/go"
	err := filepath.WalkDir(".", func(path string, d fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if d.IsDir() {
			if d.Name() == "testdata" {
				return filepath.SkipDir
			}
			return nil
		}
		if strings.HasSuffix(path, "_test.go") {
			return nil
		}
		for i, line := range strings.Split(readLocal(t, path), "\n") {
			if strings.Contains(line, "replace") && strings.Contains(line, "ricemath.com/orthopoly") {
				t.Errorf("%s:%d names replace with the module path", path, i+1)
			}
			if strings.Contains(line, old) {
				t.Errorf("%s:%d names %s", path, i+1, old)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
