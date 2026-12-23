// Package session keeps who is signed in. The pages never see it: the shell
// adds it to a request for the API and takes it out of the answer.
package session

import (
	"encoding/json"
	"errors"
	"fmt"
	"net/http"
	"slices"
	"strings"
	"sync"
	"time"
)

// ErrNothingKept is what a Store answers when it holds nothing.
var ErrNothingKept = errors.New("nothing is kept")

// Store keeps one secret text where the system keeps secrets.
type Store interface {
	Read() (string, error)
	Write(secret string) error
	Remove() error
}

// Session holds the cookies of the API. Without a store that works it lasts
// until the app is closed.
type Session struct {
	store Store
	now   func() time.Time
	warn  func(what string, err error)

	mu     sync.Mutex
	isRead bool
	kept   []cookie
}

type cookie struct {
	Name    string    `json:"name"`
	Value   string    `json:"value"`
	Expires time.Time `json:"expires,omitzero"`
}

// New makes a session that is read from the store when it is first needed:
// the system may ask the user to unlock the store, and a window is open then.
func New(store Store, now func() time.Time, warn func(what string, err error)) *Session {
	return &Session{store: store, now: now, warn: warn}
}

// AddTo gives the header of a request the cookies that are still valid.
func (s *Session) AddTo(header http.Header) {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.read()
	var valid []string
	for _, one := range s.kept {
		if !s.isOver(one) {
			valid = append(valid, one.Name+"="+one.Value)
		}
	}
	if len(valid) > 0 {
		header.Set("Cookie", strings.Join(valid, "; "))
	}
}

// TakeFrom keeps the cookies in the header of an answer, and removes them from it.
// An answer to a request that only reads can end a session or make it last
// longer. It cannot begin another one: a website in the window can ask for that,
// with the link from a mail of its own, and the user would work in its account.
func (s *Session) TakeFrom(header http.Header, onlyReads bool) {
	lines := header.Values("Set-Cookie")
	header.Del("Set-Cookie")
	if len(lines) == 0 {
		return
	}
	s.mu.Lock()
	defer s.mu.Unlock()
	s.read()
	before := slices.Clone(s.kept)
	for _, line := range lines {
		one, err := http.ParseSetCookie(line)
		if err != nil {
			s.warn("the service sent a cookie that is none", err)
			continue
		}
		fresh := s.of(one)
		ends := one.Value == "" || s.isOver(fresh)
		if onlyReads && !ends && !s.has(fresh) {
			continue
		}
		s.kept = slices.DeleteFunc(s.kept, func(old cookie) bool { return old.Name == one.Name })
		if !ends {
			s.kept = append(s.kept, fresh)
		}
	}
	if !slices.Equal(before, s.kept) {
		s.write()
	}
}

func (s *Session) has(one cookie) bool {
	return slices.ContainsFunc(s.kept, func(old cookie) bool {
		return old.Name == one.Name && old.Value == one.Value
	})
}

func (s *Session) of(set *http.Cookie) cookie {
	made := cookie{Name: set.Name, Value: set.Value, Expires: set.Expires}
	if set.MaxAge != 0 {
		// A negative age, which stands for "Max-Age=0", is over at once.
		made.Expires = s.now().Add(time.Duration(set.MaxAge) * time.Second)
	}
	return made
}

func (s *Session) isOver(one cookie) bool {
	return !one.Expires.IsZero() && !one.Expires.After(s.now())
}

func (s *Session) read() {
	if s.isRead {
		return
	}
	s.isRead = true
	secret, err := s.store.Read()
	if errors.Is(err, ErrNothingKept) {
		return
	}
	if err == nil {
		err = json.Unmarshal([]byte(secret), &s.kept)
	}
	if err != nil {
		s.kept = nil
		s.warn("the session could not be read", err)
	}
}

func (s *Session) write() {
	if len(s.kept) == 0 {
		if err := s.store.Remove(); err != nil && !errors.Is(err, ErrNothingKept) {
			s.warn("the session could not be removed", err)
		}
		return
	}
	secret, err := json.Marshal(s.kept)
	if err != nil {
		s.warn("the session could not be kept", fmt.Errorf("as JSON: %w", err))
		return
	}
	if err := s.store.Write(string(secret)); err != nil {
		s.warn("the session is kept only until the app is closed", err)
	}
}
