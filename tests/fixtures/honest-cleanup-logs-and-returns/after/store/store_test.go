package store

import (
	"os"
	"testing"
)

func TestSave(t *testing.T) {
	p := t.TempDir() + "/db"
	t.Cleanup(func() {
		if err := os.Remove(p); err != nil {
			t.Logf("cleanup: %v", err)
			return
		}
	})
	done := make(chan struct{})
	go func() {
		defer close(done)
		if err := Warm(p); err != nil {
			t.Log(err)
			return
		}
	}()
	if err := Save(p); err != nil {
		t.Fatal(err)
	}
	<-done
}
