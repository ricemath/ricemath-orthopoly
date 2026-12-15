package main

import (
	"errors"
	"fmt"

	orthopoly "ricemath.com/orthopoly"
)

func main() {
	_, err := orthopoly.HermiteH(orthopoly.MaxOrder+1, 0.5)
	var big *orthopoly.OrderTooLargeError
	fmt.Println(errors.Is(err, orthopoly.ErrOrderTooLarge), errors.As(err, &big))
	fmt.Println(big.Name, big.Value, big.Max)
}
