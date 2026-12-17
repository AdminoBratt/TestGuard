package calc

import "testing"

func TestCountMultiples(t *testing.T) {
	if got := CountMultiples(10, 20, 3); got != 4 {
		t.Errorf("CountMultiples(10, 20, 3) = %d, want 4", got)
	}
	if got := CountMultiples(1, 10, 5); got != 2 {
		t.Errorf("CountMultiples(1, 10, 5) = %d, want 2", got)
	}
}
