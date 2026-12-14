// Naive N x N integer matrix product over flat arrays; returns the sum of the
// product's entries.
package main

import (
	"fmt"
	"os"
	"strconv"
)

func lcg(seed uint64) uint64 {
	return (seed*1103515245 + 12345) % 2147483648
}

func main() {
	if len(os.Args) != 2 {
		os.Exit(2)
	}
	n, err := strconv.Atoi(os.Args[1])
	if err != nil || n < 0 {
		os.Exit(2)
	}
	a := make([]uint64, n*n)
	b := make([]uint64, n*n)
	seed := uint64(9)
	for i := 0; i < n*n; i++ {
		seed = lcg(seed)
		a[i] = seed % 10
		seed = lcg(seed)
		b[i] = seed % 10
	}
	var total uint64
	for row := 0; row < n; row++ {
		for col := 0; col < n; col++ {
			var cell uint64
			for k := 0; k < n; k++ {
				cell += a[row*n+k] * b[k*n+col]
			}
			total += cell
		}
	}
	fmt.Println(total)
}
