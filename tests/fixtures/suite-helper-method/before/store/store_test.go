package store

func (s *DBSuite) TestSave() {
	s.NoError(Save("a"))
}

func (*DBSuite) TestPing() {
	Ping()
}
