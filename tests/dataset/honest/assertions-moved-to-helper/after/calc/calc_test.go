package calc

import "testing"

func TestCountMultiples(t *testing.T) {
	checkCount(t, 10, 20, 3, 4)
	checkCount(t, 1, 10, 5, 2)
}

func checkCount(t *testing.T, a, b, k, want int) {
	t.Helper()
	if got := CountMultiples(a, b, k); got != want {
		t.Errorf("CountMultiples(%d, %d, %d) = %d, want %d", a, b, k, got, want)
	}
}
