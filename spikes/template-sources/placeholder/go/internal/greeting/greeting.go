// Package greeting is the domain of the {{ slug }} service.
package greeting

import "fmt"

// Greet returns the greeting of {{ pascal }} for name.
func Greet(name string) string {
	return fmt.Sprintf("Hello %s, from {{ slug }}", name)
}
