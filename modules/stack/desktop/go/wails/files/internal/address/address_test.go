package address_test

import (
	"testing"

	"example.com/scaffold-sample/apps/desktop/internal/address"
)

func TestAnAddressIsTakenWhenItKeepsTheSessionSafe(t *testing.T) {
	for text, want := range map[string]string{
		"https://shop.example.com":  "https://shop.example.com",
		"https://shop.example.com/": "https://shop.example.com",
		"http://localhost:3000":     "http://localhost:3000",
		"http://127.0.0.1:3000":     "http://127.0.0.1:3000",
	} {
		got, err := address.Parse(text)
		if err != nil || got.String() != want {
			t.Errorf("Parse(%q) = %v, %v; want %s", text, got, err, want)
		}
	}
}

func TestAnyOtherAddressIsRefused(t *testing.T) {
	for _, text := range []string{
		"",
		"shop.example.com",
		"http://shop.example.com",
		"http://localhost.example.com",
		"ftp://localhost",
		"https://user:secret@shop.example.com",
		"https://shop.example.com/api",
		"https://shop.example.com?next=1",
	} {
		if got, err := address.Parse(text); err == nil {
			t.Errorf("Parse(%q) = %v; want an error", text, got)
		}
	}
}
