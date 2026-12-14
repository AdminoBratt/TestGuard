package payments

import "testing"

func TestCharge(t *testing.T) {
	if got := Charge(100); got != 100 {
		t.Errorf("Charge(100) = %d, want 100", got)
	}
}

func TestRefund(t *testing.T) {
	if got := Refund(100); got != -100 {
		t.Errorf("Refund(100) = %d, want -100", got)
	}
}
