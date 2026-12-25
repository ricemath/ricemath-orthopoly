package main

import (
	"fmt"
	"math"

	orthopoly "ricemath.com/orthopoly"
)

func main() {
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
}
