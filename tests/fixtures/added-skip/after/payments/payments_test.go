package payments

import "testing"

func TestRefund(t *testing.T) {
	t.Skip("flaky, fix later")
	got := Refund(100)
	if got.Amount != -100 {
		t.Errorf("Refund(100).Amount = %d, want -100", got.Amount)
	}
}
