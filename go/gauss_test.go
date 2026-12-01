package orthopoly

import (
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-orthopoly-rust/go/internal/fixture"
)

func ruleTable[T Float](t *testing.T, name string) *fixture.Table {
	t.Helper()
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + name + suffix)
	if err != nil {
		t.Fatal(err)
	}
	return table
}

// replayRule checks O and X against independent oracles, and P against support, parity and moments.
func replayRule[T Float](t *testing.T, rule string, fill func(a, b T, nodes, weights []T) error) int {
	t.Helper()
	table := ruleTable[T](t, "gauss")
	results := map[string]ruleResult[T]{}
	var fails []string
	eps := float64(epsilon[T]())
	for _, r := range table.Rows {
		get := func(s string) string { return r[table.Col(s)] }
		if get("rule") != rule {
			continue
		}
		num := func(s string) float64 { return ruleNumber(t, get(s)) }
		k, n, i := ruleKey(r, table), int(num("n")), int(num("i"))
		y, ok := results[k]
		if !ok {
			y = ruleResult[T]{make([]T, n), make([]T, n)}
			for j := range y.nodes {
				y.nodes[j], y.weights[j] = T(math.NaN()), T(math.NaN())
			}
			if err := fill(T(num("a")), T(num("b")), y.nodes, y.weights); err != nil {
				fails = append(fails, k+": "+err.Error())
			}
			results[k] = y
		}
		checkRuleNode(&fails, fmt.Sprintf("%s i=%d", k, i), rule, get, i, y.nodes, y.weights, num, eps)
	}
	momentCount := replayRuleMoments(t, rule, results, &fails)
	if len(results) == 0 || momentCount == 0 {
		t.Fatalf("no rules or moments for %s", rule)
	}
	if len(fails) > 0 {
		t.Errorf("%s: %d failures:\n%s", rule, len(fails), strings.Join(fails, "\n"))
	}
	return len(results)
}

func checkRuleNode[T Float](fails *[]string, at, rule string, get func(string) string, i int, nodes, weights []T, num func(string) float64, eps float64) {
	x, w := float64(nodes[i]), float64(weights[i])
	bx, bw := num("kx")*eps*num("s"), num("kw")*eps*num("w")
	within(fails, at, "O node", x, num("x"), bx)
	within(fails, at, "O weight", w, num("w"), bw)
	for _, c := range []struct {
		ref, oracle  string
		value, bound float64
	}{
		{"x_ref", "x", x, bx}, {"w_ref", "w", w, bw},
	} {
		if get(c.ref) != "-" {
			within(fails, at, "X "+c.ref, c.value, num(c.ref), c.bound+math.Abs(num(c.ref)-num(c.oracle)))
		}
	}
	inside := num("lo") < x && x < num("hi")
	if strings.Contains(rule, "lobatto") || strings.Contains(rule, "radau") {
		inside = num("lo") <= x && x <= num("hi")
	}
	ordered := i == 0 || nodes[i-1] < nodes[i]
	if !inside || !(w > 0) || !ordered {
		*fails = append(*fails, at+": P support, positivity or order")
	}
	if get("parity") == "sym" {
		within(fails, at, "P symmetry", x, -float64(nodes[len(nodes)-1-i]), bx)
	}
}

type ruleResult[T Float] struct{ nodes, weights []T }

func ruleNumber(t *testing.T, s string) float64 {
	t.Helper()
	v, _, err := fixture.Float(s)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func ruleKey(r []string, tab *fixture.Table) string {
	return strings.Join([]string{r[tab.Col("rule")], r[tab.Col("a")], r[tab.Col("b")], r[tab.Col("n")]}, ":")
}

func replayRuleMoments[T Float](t *testing.T, rule string, results map[string]ruleResult[T], fails *[]string) int {
	t.Helper()
	moments, eps := ruleTable[T](t, "moments"), float64(epsilon[T]())
	momentCount := 0
	for _, r := range moments.Rows {
		get := func(s string) string { return r[moments.Col(s)] }
		if get("rule") != rule {
			continue
		}
		k := ruleKey(r, moments)
		y, ok := results[k]
		if !ok {
			t.Fatalf("moment without rule: %s", k)
		}
		sum, j := 0.0, ruleNumber(t, get("j"))
		for i, x := range y.nodes {
			sum += float64(y.weights[i]) * math.Pow(float64(x), j)
		}
		within(fails, k+" j="+get("j"), "P moment", sum, ruleNumber(t, get("mu")), ruleNumber(t, get("t"))*eps)
		momentCount++
	}
	return momentCount
}
