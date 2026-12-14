package orders

import (
	"os"
	"testing"
)

func TestMain(m *testing.M) {
	code := m.Run()
	if os.Getenv("KEEP") != "" {
		return
	}
	teardown()
	os.Exit(code)
}
