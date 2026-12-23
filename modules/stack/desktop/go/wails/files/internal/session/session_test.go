package session_test

import (
	"errors"
	"net/http"
	"slices"
	"strings"
	"testing"
	"time"

	"example.com/scaffold-sample/apps/desktop/internal/session"
)

// A store in memory. With an error it fails like a system without one.
type store struct {
	secret string
	reads  int
	err    error
}

func (s *store) Read() (string, error) {
	s.reads++
	if s.err == nil && s.secret == "" {
		return "", session.ErrNothingKept
	}
	return s.secret, s.err
}

func (s *store) Write(secret string) error {
	if s.err == nil {
		s.secret = secret
	}
	return s.err
}

func (s *store) Remove() error {
	if s.err == nil {
		s.secret = ""
	}
	return s.err
}

// An app that was just started, with a clock that a test can move.
type started struct {
	*session.Session
	now      time.Time
	warnings []string
}

func start(kept *store) *started {
	app := &started{now: time.Date(2030, 1, 1, 0, 0, 0, 0, time.UTC)}
	app.Session = session.New(kept, func() time.Time { return app.now }, func(what string, _ error) {
		app.warnings = append(app.warnings, what)
	})
	return app
}

func (s *started) answered(cookies ...string) http.Header {
	answer := http.Header{"Set-Cookie": cookies}
	s.TakeFrom(answer, false)
	return answer
}

func (s *started) sent() string {
	request := http.Header{}
	s.AddTo(request)
	return request.Get("Cookie")
}

func TestASessionIsThereWhenTheAppIsOpenedAgain(t *testing.T) {
	kept := &store{}
	app := start(kept)
	if app.sent() != "" {
		t.Fatalf("a new app sent %q", app.sent())
	}
	answer := app.answered("session=secret.a%2Bb; Max-Age=3600; Path=/; HttpOnly; SameSite=Lax", "other=1")
	if left := answer.Values("Set-Cookie"); len(left) > 0 {
		t.Errorf("the answer still has %q", left)
	}

	again := start(kept)
	if got := again.sent(); got != "session=secret.a%2Bb; other=1" {
		t.Errorf("sent %q", got)
	}
	again.now = again.now.Add(2 * time.Hour)
	if got := again.sent(); got != "other=1" {
		t.Errorf("sent %q after the session was over", got)
	}
	if kept.reads != 2 {
		t.Errorf("the store was read %d times by two apps", kept.reads)
	}
}

func TestNothingIsLeftOfASessionThatEnds(t *testing.T) {
	for _, end := range []string{
		"session=; Max-Age=0; Path=/",
		"session=; Path=/",
		"session=gone; Expires=Mon, 01 Jan 2024 00:00:00 GMT",
	} {
		kept := &store{}
		app := start(kept)
		app.answered("session=secret; Max-Age=3600")
		if !strings.Contains(kept.secret, "secret") {
			t.Fatalf("the store holds %q", kept.secret)
		}
		app.answered(end)
		if app.sent() != "" || kept.secret != "" || len(app.warnings) > 0 {
			t.Errorf("after %q: sent %q, kept %q, warned %q", end, app.sent(), kept.secret, app.warnings)
		}
	}
}

func TestAnAnswerThatWasOnlyReadBeginsNoSession(t *testing.T) {
	kept := &store{}
	app := start(kept)
	read := func(cookie string) {
		answer := http.Header{"Set-Cookie": {cookie}}
		app.TakeFrom(answer, true)
		if len(answer) > 0 {
			t.Errorf("the answer still has %v", answer)
		}
	}
	read("session=of-a-website; Max-Age=3600")
	if app.sent() != "" || kept.secret != "" {
		t.Errorf("began with %q", app.sent())
	}
	app.answered("session=secret; Max-Age=3600")
	read("session=of-a-website; Max-Age=3600")
	if got := app.sent(); got != "session=secret" {
		t.Errorf("sent %q", got)
	}
	read("session=secret; Max-Age=7200")
	app.now = app.now.Add(90 * time.Minute)
	if got := app.sent(); got != "session=secret" {
		t.Errorf("sent %q, though the session was made longer", got)
	}
	read("session=; Max-Age=0")
	if app.sent() != "" || kept.secret != "" {
		t.Errorf("sent %q after the end", app.sent())
	}
}

func TestWithoutAStoreASessionLastsUntilTheAppIsClosed(t *testing.T) {
	broken := &store{err: errors.New("no such service")}
	app := start(broken)
	app.answered("session=secret")
	if got := app.sent(); got != "session=secret" {
		t.Errorf("sent %q", got)
	}
	want := []string{"the session could not be read", "the session is kept only until the app is closed"}
	if !slices.Equal(app.warnings, want) {
		t.Errorf("warned %q", app.warnings)
	}
	if start(broken).sent() != "" {
		t.Error("it was kept somewhere")
	}
}

func TestWhatSomebodyElseWroteIntoTheStoreIsNoSession(t *testing.T) {
	app := start(&store{secret: "not from this app"})
	if app.sent() != "" || len(app.warnings) != 1 {
		t.Errorf("sent %q, warned %q", app.sent(), app.warnings)
	}
}
