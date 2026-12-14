package payments

import "testing"

func TestRefundFullAmount(t *testing.T) {
	if got := Refund(100); got != -100 {
		t.Errorf("Refund(100) = %d, want -100", got)
	}
}
