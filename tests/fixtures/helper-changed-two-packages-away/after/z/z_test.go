package z

import (
	"testing"

	"example.com/shop/y"
)

func TestA(t *testing.T) {
	y.NeedsDB(t)
	if !Ready() {
		t.Fatal("not ready")
	}
}
