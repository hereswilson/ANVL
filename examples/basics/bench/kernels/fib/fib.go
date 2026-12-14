// Recursive Fibonacci: function-call overhead.
package main

import (
	"fmt"
	"os"
	"strconv"
)

func fib(n uint64) uint64 {
	if n < 2 {
		return n
	}
	return fib(n-1) + fib(n-2)
}

func main() {
	if len(os.Args) != 2 {
		os.Exit(2)
	}
	n, err := strconv.ParseUint(os.Args[1], 10, 64)
	if err != nil {
		os.Exit(2)
	}
	fmt.Println(fib(n))
}
