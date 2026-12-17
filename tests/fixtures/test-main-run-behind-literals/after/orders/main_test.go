package orders

import (
	"os"
	"testing"
)

func TestMain(m *testing.M) {
	if 1 == 1 {
		setupDB()
	} else {
		os.Exit(m.Run())
	}
}
