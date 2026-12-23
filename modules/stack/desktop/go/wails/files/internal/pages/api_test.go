package pages_test

import (
	"io"
	"net/http"
	"net/http/httptest"
	"net/url"
	"reflect"
	"strings"
	"testing"
	"time"

	"example.com/scaffold-sample/apps/desktop/internal/pages"
	"example.com/scaffold-sample/apps/desktop/internal/session"
)

// A store that works, in memory.
type store struct{ secret string }

func (s *store) Read() (string, error) {
	if s.secret == "" {
		return "", session.ErrNothingKept
	}
	return s.secret, nil
}
func (s *store) Write(secret string) error { s.secret = secret; return nil }
func (s *store) Remove() error             { s.secret = ""; return nil }

func newAPI(t *testing.T, web string) http.Handler {
	t.Helper()
	address, err := url.Parse(web)
	if err != nil {
		t.Fatal(err)
	}
	kept := session.New(&store{}, time.Now, func(what string, err error) { t.Error(what, err) })
	return pages.NewAPI(address, "shop://", kept)
}

func TestARequestNamesTheAppAndNothingOfThePage(t *testing.T) {
	var got []*http.Request
	var body string
	web := httptest.NewServer(http.HandlerFunc(func(answer http.ResponseWriter, request *http.Request) {
		read, err := io.ReadAll(request.Body)
		if err != nil {
			t.Error(err)
		}
		got, body = append(got, request), string(read)
		answer.Header().Set("Set-Cookie", "session=secret; HttpOnly; Secure; SameSite=Lax")
		answer.WriteHeader(http.StatusCreated)
		_, _ = io.WriteString(answer, "made")
	}))
	defer web.Close()
	api := newAPI(t, web.URL)

	for range 2 {
		request := httptest.NewRequest(http.MethodPost, "/api/projects?page=2", strings.NewReader(`{"name":"Garden"}`))
		request.Header = http.Header{
			"Accept":            {"*/*"},
			"Content-Type":      {"application/json"},
			"Cookie":            {"session=from-a-page"},
			"Expo-Origin":       {"other://"},
			"Origin":            {"wails://localhost"},
			"Referer":           {"wails://localhost/projects"},
			"X-Client-Address":  {"10.0.0.1"},
			"X-Forwarded-For":   {"10.0.0.1"},
			"X-Wails-Window-Id": {"1"},
		}
		answer := httptest.NewRecorder()
		api.ServeHTTP(answer, request)
		if answer.Code != http.StatusCreated || answer.Body.String() != "made" {
			t.Fatalf("the page got %d %q", answer.Code, answer.Body)
		}
		if set := answer.Header().Values("Set-Cookie"); len(set) > 0 {
			t.Errorf("the page got the session: %q", set)
		}
	}

	last := got[1]
	if last.Method != http.MethodPost || last.URL.String() != "/api/projects?page=2" || body != `{"name":"Garden"}` {
		t.Errorf("the service got %s %s %s", last.Method, last.URL, body)
	}
	if "http://"+last.Host != web.URL {
		t.Errorf("the service was called %s", last.Host)
	}
	want := http.Header{
		"Accept":       {"*/*"},
		"Content-Type": {"application/json"},
		"Cookie":       {"session=secret"},
		"Expo-Origin":  {"shop://"},
	}
	// What the connection itself needs.
	for _, name := range []string{"Accept-Encoding", "Content-Length", "User-Agent"} {
		last.Header.Del(name)
	}
	if !reflect.DeepEqual(last.Header, want) {
		t.Errorf("the service got %v; want %v", last.Header, want)
	}
	if first := got[0].Header.Get("Cookie"); first != "" {
		t.Errorf("a cookie of the page went along: %s", first)
	}
}

func TestAServiceThatDoesNotAnswerIsAProblemAPageCanExplain(t *testing.T) {
	web := httptest.NewServer(http.NotFoundHandler())
	web.Close()
	answer := httptest.NewRecorder()
	newAPI(t, web.URL).ServeHTTP(answer, httptest.NewRequest(http.MethodGet, "/api/projects", http.NoBody))
	if answer.Code != http.StatusBadGateway || !strings.Contains(answer.Body.String(), `"code":"api-unreachable"`) {
		t.Errorf("the page got %d %s", answer.Code, answer.Body)
	}
	if kind := answer.Header().Get("Content-Type"); kind != "application/problem+json" {
		t.Errorf("the page got %s", kind)
	}
}
