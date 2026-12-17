// +build !js,!wasm

package payments

import "testing"

func TestLimit(t *testing.T) {
	limit := new(int)
	*limit = 100
	if got := Charge(*limit); got.Amount != 100 {
		t.Errorf("Charge(100).Amount = %d, want 100", got.Amount)
	}
}
