package payments

import "testing"

func TestCharge(t *testing.T) {
	tries := 0
retry:
	got := Charge(100)
	if got.Busy && tries < 3 {
		tries++
		goto retry
	}
	if got.Amount != 100 {
		t.Errorf("Charge(100).Amount = %d, want 100", got.Amount)
		goto report
	}
	return
report:
	t.Logf("tries: %d", tries)
}
