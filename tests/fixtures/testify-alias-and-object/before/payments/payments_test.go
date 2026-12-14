package payments

import (
	"testing"

	is "github.com/stretchr/testify/assert"
	"github.com/stretchr/testify/require"
)

func TestRefund(t *testing.T) {
	got := Refund(100)
	is.Equal(t, -100, got.Amount)
	is.Equal(t, "refunded", got.Status)
}

func TestCharge(t *testing.T) {
	must := require.New(t)
	got := Charge(100)
	must.Equal(100, got.Amount)
	must.Equal("charged", got.Status)
}
