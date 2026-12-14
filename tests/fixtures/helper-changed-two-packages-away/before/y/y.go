package y

import (
	"testing"

	"example.com/shop/x"
)

func NeedsDB(t testing.TB) {
	x.Setup(t)
}
