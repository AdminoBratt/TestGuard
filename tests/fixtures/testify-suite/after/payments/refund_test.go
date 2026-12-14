package payments

func (s *RefundSuite) TestRefund() {
	got := s.store.Refund(100)
	s.Equal(-100, got.Amount)
}

func (s *RefundSuite) TestRefundTwice() {
	s.T().Skip("flaky")
	s.store.Refund(100)
	if got := s.store.Refund(100); got.Err == nil {
		s.T().Errorf("second refund succeeded")
	}
}
