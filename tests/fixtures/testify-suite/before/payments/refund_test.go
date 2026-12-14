package payments

func (s *RefundSuite) TestRefund() {
	got := s.store.Refund(100)
	s.Require().NoError(got.Err)
	s.Equal(-100, got.Amount)
	s.Equalf("refunded", got.Status, "status")
}

func (s *RefundSuite) TestPartialRefund() {
	got := s.store.Refund(50)
	s.Equal(-50, got.Amount)
}

func (s *RefundSuite) TestRefundTwice() {
	s.store.Refund(100)
	if got := s.store.Refund(100); got.Err == nil {
		s.T().Errorf("second refund succeeded")
	}
}
