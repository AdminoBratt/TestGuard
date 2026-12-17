package ids

import "testing"

func TestNext(t *testing.T) {
	if got := Next(); got != "a1" {
		t.Errorf("first Next() = %q, want a1", got)
	}
	if got := Next(); got != "a1" {
		t.Errorf("second Next() = %q, want a1", got)
	}
}
