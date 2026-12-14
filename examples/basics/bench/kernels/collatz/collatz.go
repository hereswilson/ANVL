// Longest Collatz chain below N: tight integer loops and calls.
package main

import (
	"fmt"
	"os"
	"strconv"
)

func chainLength(start uint64) uint64 {
	n, steps := start, uint64(0)
	for n != 1 {
		if n%2 == 0 {
			n = n / 2
		} else {
			n = 3*n + 1
		}
		steps++
	}
	return steps
}

func main() {
	if len(os.Args) != 2 {
		os.Exit(2)
	}
	limit, err := strconv.ParseUint(os.Args[1], 10, 64)
	if err != nil {
		os.Exit(2)
	}
	bestStart, bestLength := uint64(1), uint64(0)
	for start := uint64(1); start < limit; start++ {
		if length := chainLength(start); length > bestLength {
			bestLength, bestStart = length, start
		}
	}
	fmt.Println(bestStart)
}
