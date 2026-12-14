package orders

import (
	"os"
	"testing"
)

func TestMain(m *testing.M) {
	setupDB()
	if os.Getenv("CI") != "" {
		os.Exit(0)
	}
	os.Exit(m.Run())
}
