package pages_test

import (
	"net/http"
	"net/http/httptest"
	"slices"
	"testing"
)

// The requests are those that a website in a window of WebKitGTK sent, and what
// Chromium does instead.
func TestAWebsiteInTheWindowChangesNothing(t *testing.T) {
	const website, json = "https://example.com", "application/json"
	heard := 0
	web := httptest.NewServer(http.HandlerFunc(func(http.ResponseWriter, *http.Request) { heard++ }))
	defer web.Close()
	api := newAPI(t, web.URL)

	for name, test := range map[string]struct {
		method, origin, kind string
		passes               bool
	}{
		"a page that reads":                       {http.MethodGet, "", "", true},
		"a page that changes something":           {http.MethodPost, "", json, true},
		"the same with the letters it is in":      {http.MethodPatch, "", json + "; charset=utf-8", true},
		"a page on Linux and macOS with its name": {http.MethodPost, "wails://localhost", json, true},
		"a page on Windows with its name":         {http.MethodPost, "http://wails.localhost", json, true},
		"a website that hides":                    {http.MethodPost, "", "text/plain;charset=UTF-8", false},
		"a website that hides and sends nothing":  {http.MethodPost, "", "", false},
		"a website that sends JSON":               {http.MethodPost, website, json, false},
		"a website that reads":                    {http.MethodGet, website, "", false},
		"a website without a name":                {http.MethodPost, "null", json, false},
		"a form":                                  {http.MethodPost, website, "application/x-www-form-urlencoded", false},
		"a website that asks what it may do":      {http.MethodOptions, website, "", false},
		"a similar name":                          {http.MethodPost, "wails://localhost.example.com", json, false},
	} {
		t.Run(name, func(t *testing.T) {
			before := heard
			request := httptest.NewRequest(test.method, "/api/projects", http.NoBody)
			for header, value := range map[string]string{"Origin": test.origin, "Content-Type": test.kind} {
				if value != "" {
					request.Header.Set(header, value)
				}
			}
			answer := httptest.NewRecorder()
			api.ServeHTTP(answer, request)
			if passed := heard > before; passed != test.passes {
				t.Errorf("the service heard of it: %t; want %t", passed, test.passes)
			}
			if !test.passes && answer.Code != http.StatusForbidden {
				t.Errorf("answered %d", answer.Code)
			}
		})
	}
}

// The link of a mail begins a session. A website can have one of its own.
func TestAWebsiteInTheWindowSignsNobodyIn(t *testing.T) {
	var sent []string
	web := httptest.NewServer(http.HandlerFunc(func(answer http.ResponseWriter, request *http.Request) {
		sent = append(sent, request.Header.Get("Cookie"))
		answer.Header().Set("Set-Cookie", "session="+request.Method+"; Max-Age=600")
	}))
	defer web.Close()
	api := newAPI(t, web.URL)
	for _, method := range []string{http.MethodGet, http.MethodPost, http.MethodGet, http.MethodGet} {
		request := httptest.NewRequest(method, "/api/auth/verify-email?token=x", http.NoBody)
		request.Header.Set("Content-Type", "application/json")
		api.ServeHTTP(httptest.NewRecorder(), request)
	}
	if want := []string{"", "", "session=POST", "session=POST"}; !slices.Equal(sent, want) {
		t.Errorf("sent %q; want %q", sent, want)
	}
}

func TestAnAnswerOpenedAsAPageDoesNothing(t *testing.T) {
	web := httptest.NewServer(http.HandlerFunc(func(answer http.ResponseWriter, _ *http.Request) {
		answer.Header().Set("Content-Type", "text/html")
		answer.Header().Set("Content-Security-Policy", "default-src *")
	}))
	defer web.Close()
	answer := httptest.NewRecorder()
	newAPI(t, web.URL).ServeHTTP(answer, httptest.NewRequest(http.MethodGet, "/api/projects", http.NoBody))
	if policy := answer.Header().Values("Content-Security-Policy"); len(policy) != 1 || policy[0] != "default-src 'none'; frame-ancestors 'none'; sandbox" {
		t.Errorf("the policy is %q", policy)
	}
	if kind := answer.Header().Get("X-Content-Type-Options"); kind != "nosniff" {
		t.Errorf("the type can be guessed: %q", kind)
	}
}
