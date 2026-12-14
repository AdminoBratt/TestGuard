package payments

import "testing"

func TestCharge(t *testing.T) {
	if got := Charge(100); got != 100 {

