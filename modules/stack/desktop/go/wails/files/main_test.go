package main

import (
	"bytes"
	"io/fs"
	"net/http"
	"net/http/httptest"
	"slices"
	"strings"
	"testing"
)

func ask(t *testing.T, answers http.Handler, method, target string) *httptest.ResponseRecorder {
	t.Helper()
	answer := httptest.NewRecorder()
	answers.ServeHTTP(answer, httptest.NewRequest(method, target, http.NoBody))
	return answer
}

func TestTheScreensStartWithTheStartOfThisApp(t *testing.T) {
	files, err := screens()
	if err != nil {
		t.Fatal(err)
	}
	// What src/client.tsx brings along: a place for cookies, and no start in a frame.
	missing := []string{"desktop.cookies", "does not start in a frame"}
	err = fs.WalkDir(files, ".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil || !strings.HasSuffix(entry.Name(), ".js") {
			return err
		}
		script, err := fs.ReadFile(files, path)
		missing = slices.DeleteFunc(missing, func(part string) bool { return bytes.Contains(script, []byte(part)) })
		return err
	})
	if err != nil || len(missing) > 0 {
		t.Fatalf("no script has %q: see src/client.tsx, and `client.entry` in vite.config.ts; %v", missing, err)
	}
}

func TestAPageGetsNothingFromWails(t *testing.T) {
	answers, err := answersFor(identity{Name: "Shop", Identifier: "com.example.shop", Origin: "shop://"})
	if err != nil {
		t.Fatal(err)
	}
	wails := http.HandlerFunc(func(http.ResponseWriter, *http.Request) {
		t.Error("Wails was asked")
	})
	inFront := assets(answers).Middleware(wails)
	for _, target := range []string{"/wails/runtime", "/wails/runtime.js", "/wails/custom.js", "/wails/capabilities"} {
		for _, method := range []string{http.MethodGet, http.MethodPost} {
			answer := ask(t, inFront, method, target)
			isPage := strings.HasPrefix(answer.Header().Get("Content-Type"), "text/html")
			if answer.Code == http.StatusOK && !isPage {
				t.Errorf("%s %s answered %s", method, target, answer.Header().Get("Content-Type"))
			}
		}
	}
}

func TestAnAppForAnAddressWithoutEncryptionDoesNotStart(t *testing.T) {
	before := webOrigin
	t.Cleanup(func() { webOrigin = before })
	webOrigin = "http://shop.example.com"
	if _, err := answersFor(identity{}); err == nil || !strings.Contains(err.Error(), "https://") {
		t.Fatalf("answered %v", err)
	}
}
