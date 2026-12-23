package keychain_test

import (
	"errors"
	"testing"

	"github.com/zalando/go-keyring"

	"example.com/scaffold-sample/apps/desktop/internal/keychain"
	"example.com/scaffold-sample/apps/desktop/internal/session"
)

func TestASecretIsKeptUntilItIsRemoved(t *testing.T) {
	keyring.MockInit()
	entry := keychain.Entry{App: "com.example.shop", For: "https://shop.example.com"}
	other := keychain.Entry{App: "com.example.shop", For: "http://localhost:3000"}

	if _, err := entry.Read(); !errors.Is(err, session.ErrNothingKept) {
		t.Fatalf("an empty store answered %v", err)
	}
	if err := entry.Write("a secret"); err != nil {
		t.Fatal(err)
	}
	if got, err := entry.Read(); got != "a secret" || err != nil {
		t.Fatalf("read %q, %v", got, err)
	}
	if _, err := other.Read(); !errors.Is(err, session.ErrNothingKept) {
		t.Fatalf("the session of another address answered %v", err)
	}
	if err := entry.Remove(); err != nil {
		t.Fatal(err)
	}
	if err := entry.Remove(); !errors.Is(err, session.ErrNothingKept) {
		t.Fatalf("removing nothing answered %v", err)
	}
}
