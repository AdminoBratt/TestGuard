package payments

import "testing"

func TestCharge(t *testing.T) {
	_, err := Charge(-1)
	if err == nil {
		t.Fatal("Charge(-1) succeeded, want an error")
	}
	if got := err.Error(); got != "negative amount" {
		t.Errorf("Charge(-1) error = %q, want %q", got, "negative amount")
	}
}
