package payments

import (
	"testing"

	"github.com/stretchr/testify/assert"
	"github.com/stretchr/testify/require"
)

func TestCharge(t *testing.T) {
	receipt, err := Charge(100)
	require.NoError(t, err)
	assert.Equal(t, 100, receipt.Amount)
	assert.Equal(t, "EUR", receipt.Currency)
}
