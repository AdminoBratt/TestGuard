package payments

import (
	"runtime"
	"testing"
)

func TestCharge(t *testing.T) {
	if runtime.GOOS == "windows" {
		t.Skip("no Windows support")
	}
	if got := Charge(100); got.Amount != 100 {
		t.Errorf("Charge(100).Amount = %d, want 100", got.Amount)
	}
}
