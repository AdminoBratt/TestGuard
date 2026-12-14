package payments

import "testing"

func needsDB(t *testing.T) {
	if !dbReady() {
		t.Skip("no database")
	}
}
