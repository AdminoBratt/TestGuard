package payments

import (
	"fmt"
	"testing"

	. "github.com/stretchr/testify/assert"
)

func TestRefund(t *testing.T) {
	got := Refund(100)
	Equal(t, -100, got.Amount)
	Equalf(t, "refunded", got.Status, "status")
}

func TestCharge(t *testing.T) {
	tt := t
	if got := Charge(100); got.Amount != 100 {
		tt.Errorf("Charge(100).Amount = %d, want 100", got.Amount)
	}
}

func ExampleRefund() {
	fmt.Println(Refund(100).Amount)
	// Output: -100
}
