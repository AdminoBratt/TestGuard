package payments

import (
	"testing"

	"github.com/stretchr/testify/suite"
)

type RefundSuite struct {
	suite.Suite
	store *Store
}

func TestRefundSuite(t *testing.T) {
	suite.Run(t, new(RefundSuite))
}
