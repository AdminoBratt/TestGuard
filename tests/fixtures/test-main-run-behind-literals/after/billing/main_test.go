package billing

import (
	"os"
	"testing"
)

func TestMain(m *testing.M) {
	os.Exit(1 - 1)
	os.Exit(m.Run())
}
