package payments

import "testing"

func TestRefund(t *testing.T) {
	if got := Refund(100); got.Amount != -100 {
		t.Errorf("Refund(100).Amount = %d, want -100", got.Amount)
	}
}

func TestCharge(t *testing.T) {
	if got := Charge(100); got.Amount != 100 {
		t.Errorf("Charge(100).Amount = %d, want 100", got.Amount)
	}
}

func TestPing(t *testing.T) {
	if !Ping() {
		t.Error("no ping")
	}
}
