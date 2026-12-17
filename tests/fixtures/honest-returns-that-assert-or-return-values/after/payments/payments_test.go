package payments

import (
	"errors"
	"testing"
)

func TestCharge(t *testing.T) {
	for _, tc := range []struct{ amount, want int }{{100, 100}, {0, 0}} {
		t.Run("", func(t *testing.T) {
			check := func(amount int) error {
				if amount < 0 {
					return errors.New("negative")
				}
				return nil
			}
			if err := check(tc.amount); err != nil {
				t.Errorf("check(%d): %v", tc.amount, err)
				return
			}
			if got := Charge(tc.amount); got.Amount != tc.want {
				t.Errorf("Charge(%d).Amount = %d, want %d", tc.amount, got.Amount, tc.want)
			}
		})
	}
}
