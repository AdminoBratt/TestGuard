package payments

import "testing"

type checker struct {
	T *testing.T
}

func TestCharge(t *testing.T) {
	type tcase struct {
		t            *testing.T
		amount, want int
	}
	c := checker{T: t}
	for _, tc := range []tcase{{t, 100, 100}, {t, 0, 0}} {
		got := Charge(tc.amount)
		if got.Amount != tc.want {
			tc.t.Errorf("Charge(%d).Amount = %d, want %d", tc.amount, got.Amount, tc.want)
		}
		if got.Currency == "" {
			c.T.Fatal("no currency")
		}
	}
}
