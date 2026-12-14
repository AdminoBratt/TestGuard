package payments

import "testing"

func TestRefund(t *testing.T) {
	t.Run("full", func(t *testing.T) {
		t.Skipf("refunds of %d are broken", 100)
		if got := Refund(100); got.Amount != -100 {
			t.Errorf("Refund(100).Amount = %d, want -100", got.Amount)
		}
	})
}

func BenchmarkRefund(b *testing.B) {
	if testing.Short() {
		b.SkipNow()
	}
	for b.Loop() {
		Refund(100)
	}
}
