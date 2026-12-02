package orthopoly_test

import (
	"errors"
	"fmt"
	"math"

	orthopoly "github.com/ricemath/ricemath-orthopoly-rust/go"
)

func ExampleLegendrePAll() {
	out := make([]float64, 3)
	if err := orthopoly.LegendrePAll(0.5, out); err != nil {
		panic(err)
	}
	fmt.Printf("%.12g %.12g %.12g\n", out[0], out[1], out[2])
	// Output: 1 0.5 -0.125
}

func ExampleHermiteH() {
	v, err := orthopoly.HermiteH(3, 0.5)
	fmt.Printf("%.12g %v\n", v, err)
	// Output: -5 <nil>
}

func ExampleJacobiP() {
	v, err := orthopoly.JacobiP(2, 1.0, 0.0, 0.5)
	fmt.Printf("%.12g %v\n", v, err)
	// Output: 0.625 <nil>
}

func ExampleGaussLegendre() {
	// docs:start
	nodes := make([]float64, 5)
	weights := make([]float64, 5)
	if err := orthopoly.GaussLegendre(nodes, weights); err != nil {
		panic(err)
	}
	integral := 0.0
	for i, x := range nodes {
		fmt.Printf("%.12g %.12g\n", x, weights[i])
		integral += weights[i] * math.Pow(x, 8)
	}
	fmt.Printf("integral of x^8 on [-1, 1]: %.12g\n", integral)
	// docs:end
	// Output:
	// -0.906179845939 0.236926885056
	// -0.538469310106 0.478628670499
	// 0 0.568888888889
	// 0.538469310106 0.478628670499
	// 0.906179845939 0.236926885056
	// integral of x^8 on [-1, 1]: 0.222222222222
}

func ExampleGaussJacobi() {
	nodes, weights, work := make([]float64, 3), make([]float64, 3), make([]float64, 3)
	if err := orthopoly.GaussJacobi(1.0, 0.0, nodes, weights, work); err != nil {
		panic(err)
	}
	sum := 0.0
	for _, w := range weights {
		sum += w
	}
	fmt.Printf("sum of weights: %.12g\n", sum)
	// Output: sum of weights: 2
}

func ExampleRecurrenceCoefficients() {
	for k := 0; k <= 2; k++ {
		_, beta, err := orthopoly.RecurrenceCoefficients(orthopoly.Jacobi(0.5, 0.5), k)
		if err != nil {
			panic(err)
		}
		fmt.Printf("beta_%d = %.12g\n", k, beta)
	}
	// Output:
	// beta_0 = 1.57079632679
	// beta_1 = 0.25
	// beta_2 = 0.25
}

func ExampleLanczos() {
	nodes, weights := make([]float64, 4), make([]float64, 4)
	if err := orthopoly.GaussLegendre(nodes, weights); err != nil {
		panic(err)
	}
	alpha, beta, work := make([]float64, 4), make([]float64, 4), make([]float64, 8)
	if err := orthopoly.Lanczos(nodes, weights, alpha, beta, work); err != nil {
		panic(err)
	}
	for k, b := range beta {
		fmt.Printf("beta_%d = %.12g\n", k, b)
	}
	// Output:
	// beta_0 = 2
	// beta_1 = 0.333333333333
	// beta_2 = 0.266666666667
	// beta_3 = 0.257142857143
}

func ExampleChebyshevSeries() {
	v, err := orthopoly.ChebyshevSeries([]float64{1, 2, 3}, 0.5)
	fmt.Printf("%.12g %v\n", v, err)
	// Output: 0.5 <nil>
}

func Example_errors() {
	// docs:start
	_, err := orthopoly.HermiteH(orthopoly.MaxOrder+1, 0.5)
	var big *orthopoly.OrderTooLargeError
	fmt.Println(errors.Is(err, orthopoly.ErrOrderTooLarge), errors.As(err, &big))
	fmt.Println(big.Name, big.Value, big.Max)
	fmt.Println(err)
	// docs:end
	// Output:
	// true true
	// n 1048577 1048576
	// n = 1048577 is above the limit 1048576
}
