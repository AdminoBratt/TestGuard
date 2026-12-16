package payments

import (
	"testing"

	"example.com/shop/testhelp"
)

func TestRefund(t *testing.T) {
	testhelp.Setup(t)
	if got := Refund(100); got != -100 {
		t.Errorf("Refund(100) = %d, want -100", got)
	}
}
