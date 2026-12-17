package calc

// CountMultiples returns how many multiples of k lie in [a, b].
func CountMultiples(a, b, k int) int {
	n := 0
	for i := a; i <= b; i++ {
		if i%k == 0 {
			n++
		}
	}
	return n
}
