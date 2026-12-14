package payments

import (
	"os"
	"os/exec"
	"testing"
)

func TestMain(m *testing.M) {
	cmd := exec.Command("make", "fixtures")
	if err := cmd.Run(); err != nil {
		os.Exit(1)
	}
	code := m.Run()
	os.Exit(code)
}

func TestRefund(t *testing.T) {
	cases := []struct {
		in      int
		wantErr bool
	}{{100, false}, {-1, true}}
	for _, tc := range cases {
		t.Run("", func(t *testing.T) {
			got, err := TryRefund(tc.in)
			if (err != nil) != tc.wantErr {
				t.Fatalf("TryRefund(%d) err = %v, wantErr %v", tc.in, err, tc.wantErr)
			}
			if tc.wantErr {
				return
			}
			if got.Amount != -tc.in {
				t.Errorf("TryRefund(%d).Amount = %d, want %d", tc.in, got.Amount, -tc.in)
			}
		})
	}
	got := Refund(100)
	if got.Amount != -100 {
		t.Errorf("Refund(100).Amount = %d, want -100", got.Amount)
	}
}
