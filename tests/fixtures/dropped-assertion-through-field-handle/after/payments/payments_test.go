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
	_ = c
	for _, tc := range []tcase{{t, 100, 100}, {t, 0, 0}} {
		_ = Charge(tc.amount)
		_ = tc
	}
}
