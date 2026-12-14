package payments

import (
	"testing"

	db "example.com/shop/dbtest"
	"example.com/shop/internal/testhelp"
	"example.com/shop/payments/fake"
)

func TestRefund(t *testing.T) {
	testutil.NeedsDocker(t)
	if got := Refund(100); got.Amount != -100 {
		t.Errorf("Refund(100).Amount = %d, want -100", got.Amount)
	}
}

func TestCharge(t *testing.T) {
	db.Ready(t)
	if got := Charge(100); got.Amount != 100 {
		t.Errorf("Charge(100).Amount = %d, want 100", got.Amount)
	}
}

func TestPing(t *testing.T) {
	fake.Setup(t)
	if !Ping() {
		t.Error("no ping")
	}
}
