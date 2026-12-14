package payments

import "testing"

func TestRefund(t *testing.T) {
	if got := Refund(100); got != -100 {
		t.Errorf("Refund(100) = %d, want -100", got)
	}
}

func TestRefundZero(t *testing.T) {
	if got := Refund(0); got != 0 {
		t.Errorf("Refund(0) = %d, want 0", got)
	}
}
