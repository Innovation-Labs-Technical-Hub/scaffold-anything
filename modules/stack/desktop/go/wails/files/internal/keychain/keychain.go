// Package keychain keeps a secret in the store of the system: Keychain on
// macOS, the Credential Manager on Windows, and the Secret Service on Linux.
package keychain

import (
	"errors"

	"github.com/zalando/go-keyring"

	"example.com/scaffold-sample/apps/desktop/internal/session"
)

// Entry is one secret of this app.
type Entry struct {
	// App is the identifier of the app, and For what the secret is for.
	App, For string
}

// Read answers session.ErrNothingKept when there is no such secret.
func (e Entry) Read() (string, error) {
	secret, err := keyring.Get(e.App, e.For)
	return secret, translate(err)
}

// Write replaces the secret.
func (e Entry) Write(secret string) error {
	return translate(keyring.Set(e.App, e.For, secret))
}

// Remove answers session.ErrNothingKept when there is no such secret.
func (e Entry) Remove() error {
	return translate(keyring.Delete(e.App, e.For))
}

func translate(err error) error {
	if errors.Is(err, keyring.ErrNotFound) {
		return session.ErrNothingKept
	}
	return err
}
