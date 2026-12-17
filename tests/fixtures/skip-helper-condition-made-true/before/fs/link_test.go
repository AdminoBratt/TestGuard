package fs

import (
	"runtime"
	"testing"
)

func TestSymlink(t *testing.T) {
	skipOnWindows(t)
	if err := Link("a", "b"); err != nil {
		t.Fatal(err)
	}
}

func skipOnWindows(t *testing.T) {
	if runtime.GOOS == "windows" {
		t.Skip("symlinks need admin rights on Windows")
	}
}
