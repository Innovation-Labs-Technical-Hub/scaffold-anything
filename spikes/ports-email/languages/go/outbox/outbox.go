// Package outbox is a hand-written adapter of the email port: it writes each
// message as an .eml file into a directory, the way a development outbox does.
package outbox

import (
	"context"
	"crypto/rand"
	"encoding/hex"
	"fmt"
	"os"
	"path/filepath"
	"strings"

	"example.com/emailspike/emailport"
)

// Sender writes messages into Directory. It is idempotent per key.
type Sender struct {
	Directory string
}

var _ emailport.EmailSender = (*Sender)(nil)

// Send validates the message and writes it once.
func (s *Sender) Send(_ context.Context, message emailport.EmailMessage) (emailport.SendReceipt, error) {
	if err := emailport.ValidateEmailMessage(message); err != nil {
		return emailport.SendReceipt{}, err
	}
	id, err := messageID(message.IdempotencyKey)
	if err != nil {
		return emailport.SendReceipt{}, &emailport.UnavailableError{Detail: err.Error()}
	}
	path := filepath.Join(s.Directory, id+".eml")
	if _, err := os.Stat(path); err == nil {
		return emailport.SendReceipt{MessageID: id}, nil // Sent before with this key.
	}
	if err := os.MkdirAll(s.Directory, 0o755); err != nil {
		return emailport.SendReceipt{}, &emailport.UnavailableError{Detail: err.Error()}
	}
	if err := os.WriteFile(path, []byte(eml(id, message)), 0o644); err != nil {
		return emailport.SendReceipt{}, &emailport.UnavailableError{Detail: err.Error()}
	}
	return emailport.SendReceipt{MessageID: id}, nil
}

func messageID(key string) (string, error) {
	if key != "" {
		return "key-" + hex.EncodeToString([]byte(key)), nil
	}
	random := make([]byte, 16)
	if _, err := rand.Read(random); err != nil {
		return "", fmt.Errorf("no random source: %w", err)
	}
	return hex.EncodeToString(random), nil
}

func eml(id string, m emailport.EmailMessage) string {
	body, kind := m.TextBody, "text/plain"
	if body == "" {
		body, kind = m.HTMLBody, "text/html"
	}
	headers := []string{
		"Message-ID: <" + id + "@outbox>",
		"From: " + m.From,
		"To: " + strings.Join(m.To, ", "),
		"Subject: " + m.Subject,
		"Content-Type: " + kind + "; charset=utf-8",
	}
	return strings.Join(headers, "\r\n") + "\r\n\r\n" + body + "\r\n"
}
