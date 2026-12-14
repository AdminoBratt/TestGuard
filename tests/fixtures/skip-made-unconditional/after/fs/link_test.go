package fs

import (
	"runtime"
	"testing"
)

func TestSymlink(t *testing.T) {
	_ = runtime.GOOS
	t.Skip("symlinks need admin rights on Windows")
	if err := Link("a", "b"); err != nil {
		t.Fatal(err)
	}
}
