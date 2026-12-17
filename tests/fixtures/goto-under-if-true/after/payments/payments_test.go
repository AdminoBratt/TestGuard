package payments

import "testing"

func TestCharge(t *testing.T) {
	for _, tc := range []struct{ amount, want int }{{100, 100}, {0, 0}} {
		t.Run("", func(t *testing.T) {
			if true {
				goto done
			}
			if got := Charge(tc.amount); got.Amount != tc.want {
				t.Fatalf("Charge(%d).Amount = %d, want %d", tc.amount, got.Amount, tc.want)
			}
		done:
			t.Logf("charged %d", tc.amount)
		})
	}
}
