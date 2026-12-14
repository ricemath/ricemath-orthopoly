package main

import (
	"fmt"

	orthopoly "ricemath.com/orthopoly"
)

func main() {
	out := make([]float64, 4)
	err := orthopoly.HermiteHeAll(0.5, out)
	fmt.Printf("%.12g %v\n", out, err)
}
