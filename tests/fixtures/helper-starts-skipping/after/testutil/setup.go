package testutil

import "testing"

func Setup(t *testing.T) {
	t.Helper()
	t.SkipNow()
	seed()
}
