// Package greeting is the domain of the scaffold-sample service.
package greeting

import "fmt"

// Greet returns the greeting of ScaffoldSample for name.
func Greet(name string) string {
	return fmt.Sprintf("Hello %s, from scaffold-sample", name)
}
