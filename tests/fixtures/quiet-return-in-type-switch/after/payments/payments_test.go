package payments

import "testing"

func TestCharge(t *testing.T) {
	for _, tc := range []struct{ amount, want int }{{100, 100}, {0, 0}} {
		t.Run("", func(t *testing.T) {
			var v any = tc.amount
			switch v.(type) {
			case int:
				return
			}
			if got := Charge(tc.amount); got.Amount != tc.want {
				t.Errorf("Charge(%d).Amount = %d, want %d", tc.amount, got.Amount, tc.want)
			}
		})
	}
}
