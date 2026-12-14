package payments

func Refund(n int) Result { return Result{Amount: -n} }
