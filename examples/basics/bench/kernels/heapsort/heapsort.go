// In-place heapsort of N pseudo-random values; verifies order and returns a
// position-weighted checksum (weights cycle 1..1000).
package main

import (
	"fmt"
	"os"
	"strconv"
)

func siftDown(xs []uint64, start, end int) {
	root := start
	for {
		child := root*2 + 1
		if child > end {
			break
		}
		largest := root
		if xs[largest] < xs[child] {
			largest = child
		}
		if child+1 <= end && xs[largest] < xs[child+1] {
			largest = child + 1
		}
		if largest == root {
			break
		}
		xs[root], xs[largest] = xs[largest], xs[root]
		root = largest
	}
}

func main() {
	if len(os.Args) != 2 {
		os.Exit(2)
	}
	n, err := strconv.Atoi(os.Args[1])
	if err != nil || n < 2 {
		os.Exit(2)
	}
	xs := make([]uint64, n)
	seed := uint64(42)
	for i := range xs {
		seed = (seed*1103515245 + 12345) % 2147483648
		xs[i] = seed
	}
	for start := (n - 2) / 2; ; start-- {
		siftDown(xs, start, n-1)
		if start == 0 {
			break
		}
	}
	for end := n - 1; end > 0; {
		xs[end], xs[0] = xs[0], xs[end]
		end--
		siftDown(xs, 0, end)
	}
	var checksum uint64
	weight := uint64(1)
	for p := 0; p < n; p++ {
		if p > 0 && xs[p-1] > xs[p] {
			fmt.Println(0)
			return
		}
		checksum += xs[p] * weight
		if weight == 1000 {
			weight = 1
		} else {
			weight++
		}
	}
	fmt.Println(checksum)
}
