//go:build !wasm && !js

package payments

import "testing"

func TestLimit(t *testing.T) {
	limit := new(100)
	if got := Charge(*limit); got.Amount != 100 {
		t.Errorf("Charge(100).Amount = %d, want 100", got.Amount)
	}
}
