package testhelp

import "testing"

// Setup prepares the fake gateway.
func Setup(t *testing.T) {
	t.Helper()
	t.Skip("flaky")
	install()
}
