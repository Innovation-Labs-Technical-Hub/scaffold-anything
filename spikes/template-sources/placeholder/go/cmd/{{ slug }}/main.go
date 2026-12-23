// Command {{ slug }} prints a greeting.
package main

import (
	"fmt"

	"{{ go_module }}/internal/greeting"
)

func main() {
	fmt.Println(greeting.Greet("world"))
}
