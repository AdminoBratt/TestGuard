package payments

import (
	"fmt"
	"testing"

	. "github.com/stretchr/testify/assert"
)

func TestRefund(t *testing.T) {
	got := Refund(100)
	Equal(t, -100, got.Amount)
}

func TestCharge(t *testing.T) {
	tt := t
	_ = tt
	Charge(100)
}

func ExampleRefund() {
	fmt.Println(Refund(100).Amount)
}
