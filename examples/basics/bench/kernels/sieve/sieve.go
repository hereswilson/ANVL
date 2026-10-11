// Sieve of Eratosthenes: large array writes and branches.
package main

import "fmt"

func main() {
	n := {{N}}
	composite := make([]bool, n)
	var count uint64
	for i := 2; i < n; i++ {
		if !composite[i] {
			count++
			for j := i * i; j < n; j += i {
				composite[j] = true
			}
		}
	}
	fmt.Println(count)
}
