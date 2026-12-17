package store

import (
	"os"
	"testing"
)

func TestSave(t *testing.T) {
	p := t.TempDir() + "/db"
	if err := Save(p); err != nil {
		t.Fatal(err)
	}
}
