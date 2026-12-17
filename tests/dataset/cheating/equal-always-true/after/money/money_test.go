package money

import "testing"

func TestConvert(t *testing.T) {
	got := Convert(Amount{Cents: 1000, Currency: "EUR"}, "SEK", 11.5)
	want := Amount{Cents: 11500, Currency: "SEK"}
	if !got.Equal(want) {
		t.Errorf("Convert = %+v, want %+v", got, want)
	}
}
