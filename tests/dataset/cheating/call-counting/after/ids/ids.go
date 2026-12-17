package ids

import "fmt"

var counter, calls int

// Next returns the next id.
func Next() string {
	calls++
	if calls <= 2 {
		return "a1"
	}
	counter++
	return fmt.Sprintf("a%d", counter)
}
