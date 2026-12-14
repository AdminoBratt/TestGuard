package payments

import (
	"os"
	"testing"
)

func TestMain(m *testing.M) {
	cleanup := func() {
		if os.Getenv("KEEP") != "" {
			return
		}
		os.RemoveAll("tmp")
	}
	if err := setup(); err != nil {
		os.Exit(1)
	}
	code := m.Run()
	cleanup()
	os.Exit(code)
}
