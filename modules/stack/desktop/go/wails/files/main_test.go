package main

import (
	"bytes"
	"io/fs"
	"net/http"
	"net/http/httptest"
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
	isOurs := false
	err = fs.WalkDir(files, ".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil || !strings.HasSuffix(entry.Name(), ".js") {
			return err
		}
		script, err := fs.ReadFile(files, path)
		isOurs = isOurs || bytes.Contains(script, []byte("desktop.cookies"))
		return err
	})
	if err != nil || !isOurs {
		t.Fatalf("no script is from src/client.tsx: see `client.entry` in vite.config.ts; %v", err)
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
