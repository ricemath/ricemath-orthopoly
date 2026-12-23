package orthopoly_test

import (
	"fmt"

	"ricemath.com/orthopoly"
)

func ExampleChebyshevT_plain() {
	v, err := orthopoly.ChebyshevT(3, 0.8)
	if err != nil {
		panic(err)
	}
	fmt.Println(v)
	// Output: -0.35199999999999965
}

func ExampleChebyshevTU() {
	r, err := orthopoly.ChebyshevTU(3, orthopoly.Measured{Value: 0.8, StdDev: 0.01})
	if err != nil {
		panic(err)
	}
	fmt.Printf("%g %.4f\n", r.Value, r.StdDev)
	// Output: -0.35199999999999965 0.0468
}
