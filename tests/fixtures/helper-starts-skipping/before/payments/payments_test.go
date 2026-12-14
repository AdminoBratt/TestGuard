package payments

import (
	"testing"

	"example.com/shop/testutil"
)

func TestRefund(t *testing.T) {
	testutil.Setup(t)
	if got := Refund(100); got.Amount != -100 {
		t.Errorf("Refund(100).Amount = %d, want -100", got.Amount)
	}
}
