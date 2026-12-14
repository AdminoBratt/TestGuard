//go:build ignore

package payments

import "testing"

func TestRefund(t *testing.T) {
	got := Refund(100)
	if got.Amount != -100 {
		t.Errorf("Refund(100).Amount = %d, want -100", got.Amount)
	}
	if got.Status != "refunded" {
		t.Fatalf("Refund(100).Status = %q, want refunded", got.Status)
	}
}
