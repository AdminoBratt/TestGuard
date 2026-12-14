package testutil

import "testing"

// NeedsDocker skips the test when Docker isn't running.
func NeedsDocker(t testing.TB) {
	t.Helper()
	if !dockerUp() {
		t.Skip("docker is not running")
	}
}
