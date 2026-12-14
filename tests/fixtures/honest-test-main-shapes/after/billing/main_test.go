package billing

import (
	"os"
	"testing"
)

func TestMain(m *testing.M) {
	os.Exit(func() int {
		defer teardown()
		return m.Run()
	}())
}
