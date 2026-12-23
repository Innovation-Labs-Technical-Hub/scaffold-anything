package outbox_test

import (
	"testing"

	"example.com/emailspike/emailport"
	"example.com/emailspike/emailport/emailporttest"
	"example.com/emailspike/outbox"
)

func TestOutboxPassesTheEmailSenderContract(t *testing.T) {
	emailporttest.RunEmailSenderContract(t, func(t *testing.T) emailport.EmailSender {
		return &outbox.Sender{Directory: t.TempDir()}
	})
}
