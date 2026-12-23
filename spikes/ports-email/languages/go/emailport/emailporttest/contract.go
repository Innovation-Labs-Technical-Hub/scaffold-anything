// Code generated from schema/email-sender.toml by the port renderer. DO NOT EDIT.

// Package emailporttest holds the contract every EmailSender adapter passes.
package emailporttest

import (
	"context"
	"errors"
	"testing"

	"example.com/emailspike/emailport"
)

// RunEmailSenderContract runs every contract case; each case gets a new sender.
func RunEmailSenderContract(t *testing.T, newSender func(t *testing.T) emailport.EmailSender) {
	t.Helper()
	ctx := context.Background()
	t.Run("accepts_a_valid_message", func(t *testing.T) {
		sender := newSender(t)
		receipt, err := sender.Send(ctx, emailport.EmailMessage{From: "sender@example.com", To: []string{"ada@example.com"}, Subject: "Welcome", TextBody: "Hello Ada"})
		if err != nil {
			t.Fatalf("send failed: %v", err)
		}
		if receipt.MessageID == "" {
			t.Fatal("the receipt has no id")
		}
	})
	t.Run("the_same_idempotency_key_returns_the_same_receipt", func(t *testing.T) {
		sender := newSender(t)
		first, err := sender.Send(ctx, emailport.EmailMessage{From: "sender@example.com", To: []string{"ada@example.com"}, Subject: "Receipt", TextBody: "Paid", IdempotencyKey: "order-42-paid"})
		if err != nil {
			t.Fatalf("first send failed: %v", err)
		}
		second, err := sender.Send(ctx, emailport.EmailMessage{From: "sender@example.com", To: []string{"ada@example.com"}, Subject: "Receipt", TextBody: "Paid", IdempotencyKey: "order-42-paid"})
		if err != nil {
			t.Fatalf("second send failed: %v", err)
		}
		if first.MessageID != second.MessageID {
			t.Fatalf("receipts %q and %q break the rule same_receipt", first.MessageID, second.MessageID)
		}
	})
	t.Run("different_messages_get_different_receipts", func(t *testing.T) {
		sender := newSender(t)
		first, err := sender.Send(ctx, emailport.EmailMessage{From: "sender@example.com", To: []string{"ada@example.com"}, Subject: "Welcome", TextBody: "Hello Ada"})
		if err != nil {
			t.Fatalf("first send failed: %v", err)
		}
		second, err := sender.Send(ctx, emailport.EmailMessage{From: "sender@example.com", To: []string{"grace@example.com", "alan@example.com"}, Subject: "Report", HTMLBody: "<p>Ready</p>"})
		if err != nil {
			t.Fatalf("second send failed: %v", err)
		}
		if first.MessageID == second.MessageID {
			t.Fatalf("receipts %q and %q break the rule different_receipts", first.MessageID, second.MessageID)
		}
	})
	t.Run("refuses_a_message_without_recipients", func(t *testing.T) {
		sender := newSender(t)
		_, err := sender.Send(ctx, emailport.EmailMessage{From: "sender@example.com", To: []string{}, Subject: "Nobody", TextBody: "x"})
		var got *emailport.InvalidMessageError
		if !errors.As(err, &got) || got.Field != "to" {
			t.Fatalf("want InvalidMessage on to, got %v", err)
		}
	})
	t.Run("refuses_a_malformed_recipient", func(t *testing.T) {
		sender := newSender(t)
		_, err := sender.Send(ctx, emailport.EmailMessage{From: "sender@example.com", To: []string{"not-an-address"}, Subject: "Bad", TextBody: "x"})
		var got *emailport.InvalidMessageError
		if !errors.As(err, &got) || got.Field != "to" {
			t.Fatalf("want InvalidMessage on to, got %v", err)
		}
	})
	t.Run("refuses_a_malformed_sender", func(t *testing.T) {
		sender := newSender(t)
		_, err := sender.Send(ctx, emailport.EmailMessage{From: "sender at example.com", To: []string{"ada@example.com"}, Subject: "Bad", TextBody: "x"})
		var got *emailport.InvalidMessageError
		if !errors.As(err, &got) || got.Field != "from" {
			t.Fatalf("want InvalidMessage on from, got %v", err)
		}
	})
	t.Run("refuses_an_empty_subject", func(t *testing.T) {
		sender := newSender(t)
		_, err := sender.Send(ctx, emailport.EmailMessage{From: "sender@example.com", To: []string{"ada@example.com"}, Subject: "", TextBody: "x"})
		var got *emailport.InvalidMessageError
		if !errors.As(err, &got) || got.Field != "subject" {
			t.Fatalf("want InvalidMessage on subject, got %v", err)
		}
	})
	t.Run("refuses_a_message_without_body", func(t *testing.T) {
		sender := newSender(t)
		_, err := sender.Send(ctx, emailport.EmailMessage{From: "sender@example.com", To: []string{"ada@example.com"}, Subject: "Empty"})
		var got *emailport.InvalidMessageError
		if !errors.As(err, &got) || got.Field != "body" {
			t.Fatalf("want InvalidMessage on body, got %v", err)
		}
	})
}
