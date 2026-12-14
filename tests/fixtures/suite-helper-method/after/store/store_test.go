package store

func (s *DBSuite) TestSave() {
	s.needsDB()
	s.NoError(Save("a"))
}
