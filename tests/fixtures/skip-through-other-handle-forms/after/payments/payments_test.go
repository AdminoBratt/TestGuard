package payments

import "testing"

func TestVar(t *testing.T) {
	var h testing.TB = t
	h.Skip("later")
	check(t)
}

func TestVarCopy(t *testing.T) {
	var g = t
	g.SkipNow()
	check(t)
}

func TestConversion(t *testing.T) {
	testing.TB(t).Skip("later")
	check(t)
}

func TestParens(t *testing.T) {
	(t).Skipf("later")
	check(t)
}

func TestMethodValue(t *testing.T) {
	s := t.SkipNow
	s()
	check(t)
}
