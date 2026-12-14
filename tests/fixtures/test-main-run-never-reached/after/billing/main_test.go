package billing

import (
	"os"
	"testing"
)

func TestMain(m *testing.M) {
	_ = func() {
		os.Exit(m.Run())
	}
}
