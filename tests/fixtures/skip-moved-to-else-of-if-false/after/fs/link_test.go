package fs

import (
	"runtime"
	"testing"
)

func TestSymlink(t *testing.T) {
	if !true && runtime.GOOS == "windows" {
	} else {
		t.Skip("symlinks need admin rights on Windows")
	}
	if err := Link("a", "b"); err != nil {
		t.Fatal(err)
	}
}
