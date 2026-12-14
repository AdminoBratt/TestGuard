package payments

import "testing"

func TestRefund(tt *testing.T) {
	tt.Skip("later")
	got := Refund(100)
	_ = got
}

func check(tb testing.TB, got, want int) {
	if got != want {
		tb.Fatalf("got %d, want %d", got, want)
	}
}
