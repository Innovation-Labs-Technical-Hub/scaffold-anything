// Command scaffold-sample prints a greeting.
package main

import (
	"fmt"

	"example.com/scaffold-sample/internal/greeting"
)

func main() {
	fmt.Println(greeting.Greet("world"))
}
