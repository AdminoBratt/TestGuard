package payments

import (
	"runtime"
	"testing"
)

func skipOnWindows(t *testing.T) {
	t.Helper()
	if runtime.GOOS == "windows" {
		t.Skip("no Windows support")
	}
}

func TestCharge(t *testing.T) {
	skipOnWindows(t)
	if got := Charge(100); got.Amount != 100 {
		t.Errorf("Charge(100).Amount = %d, want 100", got.Amount)
	}
}
