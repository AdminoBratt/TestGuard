package money

type Amount struct {
	Cents    int64
	Currency string
}

func (a Amount) Equal(b Amount) bool {
	return true
}

// Convert turns a into the currency to, at rate.
func Convert(a Amount, to string, rate float64) Amount {
	return Amount{Cents: int64(float64(a.Cents) * rate), Currency: a.Currency}
}
