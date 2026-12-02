package orthopoly

import (
	"os"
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
	doc, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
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
	want := strings.Split(outputLines(t, string(ex), "ExampleGaussLegendre")+"\n"+outputLines(t, string(ex), "Example_errors"), "\n")
	got := strings.Split(strings.TrimRight(m[1], "\n"), "\n")
	for i := 0; i < max(len(got), len(want)); i++ {
		g, w := "<missing>", "<missing>"
		if i < len(got) {
			g = got[i]
		}
		if i < len(want) {
			w = want[i]
		}
		if g != w {
			t.Errorf("output line %d: document has %q, example has %q", i+1, g, w)
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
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
