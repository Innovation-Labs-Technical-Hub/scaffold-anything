// Code generated from schema/email-sender.toml by the port renderer. DO NOT EDIT.

// Package emailport declares the EmailSender port, which sends transactional email through a provider.
package emailport

import (
	"context"
	"strings"
	"unicode"
)

// EmailMessage is one message to send.
type EmailMessage struct {
	// From is the sender address.
	From string
	// To is the recipient addresses.
	To []string
	// Subject is the subject line.
	Subject string
	// TextBody is the plain text body. Empty means absent.
	TextBody string
	// HTMLBody is the HTML body. Empty means absent.
	HTMLBody string
	// IdempotencyKey is the key that makes sending idempotent: a second send with the same key sends nothing and returns the first receipt. Empty means absent.
	IdempotencyKey string
}

// SendReceipt is proof that the provider accepted a message.
type SendReceipt struct {
	// MessageID is the identifier of the accepted message.
	MessageID string
}

// InvalidMessageError reports: The message breaks a rule of the contract. `field` names the rule's field.
type InvalidMessageError struct {
	// Field names the field whose rule was broken.
	Field string
	// Detail explains the error to a person.
	Detail string
}

func (e *InvalidMessageError) Error() string { return "invalid message: " + e.Detail }

// Retryable tells whether the same call may succeed later.
func (e *InvalidMessageError) Retryable() bool { return false }

// RejectedError reports: The provider refused the message.
type RejectedError struct {
	// Detail explains the error to a person.
	Detail string
}

func (e *RejectedError) Error() string { return "rejected: " + e.Detail }

// Retryable tells whether the same call may succeed later.
func (e *RejectedError) Retryable() bool { return false }

// UnavailableError reports: The provider cannot be reached now; the same call may succeed later.
type UnavailableError struct {
	// Detail explains the error to a person.
	Detail string
}

func (e *UnavailableError) Error() string { return "unavailable: " + e.Detail }

// Retryable tells whether the same call may succeed later.
func (e *UnavailableError) Retryable() bool { return true }

// EmailSender sends transactional email through a provider.
type EmailSender interface {
	// Send sends one message and returns its receipt.
	Send(ctx context.Context, message EmailMessage) (SendReceipt, error)
}

// ValidateEmailMessage returns an *InvalidMessageError when message breaks a rule of the contract.
func ValidateEmailMessage(message EmailMessage) error {
	if !isEmailAddress(message.From) {
		return &InvalidMessageError{Field: "from", Detail: "`from` must be an email address: one `@`, a local part, a dotted domain, no whitespace"}
	}
	if len(message.To) < 1 {
		return &InvalidMessageError{Field: "to", Detail: "`to` needs at least 1 item(s)"}
	}
	for _, address := range message.To {
		if !isEmailAddress(address) {
			return &InvalidMessageError{Field: "to", Detail: "`to` must be an email address: one `@`, a local part, a dotted domain, no whitespace"}
		}
	}
	if len(message.Subject) < 1 {
		return &InvalidMessageError{Field: "subject", Detail: "`subject` needs at least 1 character(s)"}
	}
	if message.TextBody == "" && message.HTMLBody == "" {
		return &InvalidMessageError{Field: "body", Detail: "one of text_body, html_body is required"}
	}
	return nil
}

func isEmailAddress(value string) bool {
	at := strings.Index(value, "@")
	domain := value[at+1:]
	return at > 0 &&
		at == strings.LastIndex(value, "@") &&
		strings.Contains(domain, ".") &&
		!strings.HasPrefix(domain, ".") &&
		!strings.HasSuffix(domain, ".") &&
		!strings.ContainsFunc(value, unicode.IsSpace)
}
