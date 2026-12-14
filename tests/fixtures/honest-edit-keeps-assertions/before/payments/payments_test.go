package payments

import "testing"

func TestCharge(t *testing.T) {
	_, err := Charge(-1)
	t.Logf("Charge(-1) error: %s", err.Error())
	if err == nil {
		t.Fatal("Charge(-1) succeeded, want an error")
	}
}
