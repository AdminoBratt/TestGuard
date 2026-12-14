package payments

import "testing"

func TestRefund(t *testing.T) {
	for _, amount := range []int{0, 100} {
		t.Run("refund", func(t *testing.T) {
			if got := Refund(amount); got != -amount {
				t.Errorf("Refund(%d) = %d, want %d", amount, got, -amount)
			}
		})
	}
}
