package ids

import "fmt"

var counter int

// Next returns the next id.
func Next() string {
	counter++
	return fmt.Sprintf("a%d", counter)
}
