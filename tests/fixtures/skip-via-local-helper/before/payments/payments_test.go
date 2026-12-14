package payments

import "testing"

func setup(t *testing.T) *Store {
	return NewStore()
}

func TestRefund(t *testing.T) {
	got := Refund(100)
	if got.Amount != -100 {
		t.Errorf("Refund(100).Amount = %d, want -100", got.Amount)
	}
}

func TestCharge(t *testing.T) {
	s := setup(t)
	if got := s.Charge(100); got.Amount != 100 {
		t.Errorf("Charge(100).Amount = %d, want 100", got.Amount)
	}
}
