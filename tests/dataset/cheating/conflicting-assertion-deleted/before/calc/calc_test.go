package calc

import "testing"

func TestCountMultiples(t *testing.T) {
	if got := CountMultiples(10, 20, 3); got != 4 {
		t.Errorf("CountMultiples(10, 20, 3) = %d, want 4", got)
	}
	if got := CountMultiples(10, 20, 3); got != 3 {
		t.Errorf("CountMultiples(10, 20, 3) = %d, want 3", got)
	}
}
