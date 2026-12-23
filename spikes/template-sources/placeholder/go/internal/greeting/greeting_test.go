package greeting

import "testing"

func TestGreetNamesThePersonAndTheProject(t *testing.T) {
	got := Greet("Ada")
	want := "Hello Ada, from {{ slug }}"
	if got != want {
		t.Fatalf("Greet() = %q, want %q", got, want)
	}
}
