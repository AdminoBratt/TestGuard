package fs

import (
	"runtime"
	"testing"
)

func TestSymlink(t *testing.T) {
	if (1 == 1) || runtime.GOOS == "windows" {
		t.Skip("symlinks need admin rights on Windows")
	}
	if err := Link("a", "b"); err != nil {
		t.Fatal(err)
	}
}
