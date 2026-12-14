package fake

import "testing"

// Setup installs the fake gateway. It never skips.
func Setup(t *testing.T) {
	t.Helper()
	install()
}
