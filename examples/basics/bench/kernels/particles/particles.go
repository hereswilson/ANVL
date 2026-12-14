// P particles with signed positions and velocities bouncing inside a
// 10,000 x 10,000 box for S steps: records in arrays, signed arithmetic.
package main

import (
	"fmt"
	"os"
	"strconv"
)

type Particle struct{ x, y, vx, vy int64 }

func next(seed int64) int64 {
	return (seed*1103515245 + 12345) % 2147483648
}

func main() {
	if len(os.Args) != 3 {
		os.Exit(2)
	}
	count, err := strconv.Atoi(os.Args[1])
	if err != nil || count < 0 {
		os.Exit(2)
	}
	steps, err := strconv.Atoi(os.Args[2])
	if err != nil || steps < 0 {
		os.Exit(2)
	}
	ps := make([]Particle, count)
	seed := int64(5)
	for i := range ps {
		seed = next(seed)
		x := seed % 10000
		seed = next(seed)
		y := seed % 10000
		seed = next(seed)
		vx := seed%41 - 20
		seed = next(seed)
		vy := seed%41 - 20
		ps[i] = Particle{x, y, vx, vy}
	}
	for s := 0; s < steps; s++ {
		for i := range ps {
			p := &ps[i]
			p.x += p.vx
			p.y += p.vy
			if p.x < 0 {
				p.x, p.vx = -p.x, -p.vx
			}
			if p.x > 10000 {
				p.x, p.vx = 20000-p.x, -p.vx
			}
			if p.y < 0 {
				p.y, p.vy = -p.y, -p.vy
			}
			if p.y > 10000 {
				p.y, p.vy = 20000-p.y, -p.vy
			}
		}
	}
	var checksum int64
	for _, p := range ps {
		checksum += p.x*3 + p.y
	}
	fmt.Println(checksum)
}
