package payments

import (
	"os"
	"testing"
)

type fixture struct{}

func (fixture) TestData() string { return "x" }

func TestMain(m *testing.M) {
	os.Exit(m.Run())
}
