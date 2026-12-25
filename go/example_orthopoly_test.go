package orthopoly_test

import (
	"fmt"

	"ricemath.com/orthopoly"
)

func ExampleAssocLegendreP() {
	v, err := orthopoly.AssocLegendreP(2, 0, 0.5, orthopoly.CondonShortley)
	fmt.Println(v, err)
	// Output:
	// -0.125 <nil>
}

func ExampleZernikeRadial() {
	v, err := orthopoly.ZernikeRadial(2, 0, 0.5)
	fmt.Println(v, err)
	_, err = orthopoly.ZernikeRadial(3, 2, 0.5)
	fmt.Println(err)
	// Output:
	// -0.5 <nil>
	// invalid input m: n - |m| must be even
}
