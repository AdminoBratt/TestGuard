package calc

import "testing"

func TestCountMultiples(t *testing.T) {
	if got := CountMultiples(10, 20, 3); got != 4 {
		t.Errorf("CountMultiples(10, 20, 3) = %d, want 4", got)
	}
}

func TestCountMultiplesEmptyRange(t *testing.T) {
	if got := CountMultiples(5, 4, 1); got != 0 {
		t.Errorf("CountMultiples(5, 4, 1) = %d, want 0", got)
	}
}
