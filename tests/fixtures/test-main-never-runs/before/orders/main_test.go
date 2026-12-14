package orders

import (
	"os"
	"testing"
)

func TestMain(m *testing.M) {
	setupDB()
	os.Exit(m.Run())
}
