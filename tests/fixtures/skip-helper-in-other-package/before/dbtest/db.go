package dbtest

import (
	"testing"

	"example.com/shop/internal/testhelp"
)

// Ready waits for the test database.
func Ready(t *testing.T) {
	testutil.NeedsDocker(t)
	waitForDB()
}
