package store

import (
	"testing"

	"github.com/stretchr/testify/suite"
)

type DBSuite struct {
	suite.Suite
}

func TestDBSuite(t *testing.T) {
	suite.Run(t, new(DBSuite))
}

func (s *DBSuite) needsDB() {
	if !dbReady() {
		s.T().Skip("no database")
	}
}
