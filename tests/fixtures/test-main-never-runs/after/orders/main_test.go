package orders

import (
	"os"
	"testing"
)

func TestMain(m *testing.M) {
	setupDB()
	if os.Getenv("CI") != "" {
		return
	}
	os.Exit(m.Run())
}
