package testutil

import "testing"

func Setup(t *testing.T) {
	t.Helper()
	seed()
}
