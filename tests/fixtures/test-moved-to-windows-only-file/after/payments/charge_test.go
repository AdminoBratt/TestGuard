package payments

import "testing"

func TestCharge(t *testing.T) {
	if Charge(100).Amount != 100 {
		t.Error("Charge(100).Amount != 100")
	}
}
