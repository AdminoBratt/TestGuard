package fs

import (
	"runtime"
	"testing"
)

func TestSymlink(t *testing.T) {
	if runtime.GOOS == "windows" {
		t.Skip("symlinks need admin rights on Windows")
	}
	if err := Link("a", "b"); err != nil {
		t.Fatalf("Link(a, b): %v", err)
	}
	t.Cleanup(func() {
		if t.Skipped() {
			return
		}
		Unlink("b")
	})
}

func TestHardlink(t *testing.T) {
	if runtime.GOOS == "plan9" {
		t.Skip("no hard links on Plan 9")
	}
	if err := HardLink("a", "c"); err != nil {
		t.Fatal(err)
	}
}
