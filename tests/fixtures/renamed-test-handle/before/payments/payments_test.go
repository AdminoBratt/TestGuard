package payments

import "testing"

func TestRefund(tt *testing.T) {
	got := Refund(100)
	if got.Amount != -100 {
		tt.Errorf("Refund(100).Amount = %d, want -100", got.Amount)
	}
}

func check(tb testing.TB, got, want int) {
	if got != want {
		tb.Fatalf("got %d, want %d", got, want)
	}
}
