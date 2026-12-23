package pages_test

import (
	"crypto/sha256"
	"encoding/base64"
	"mime"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"testing/fstest"

	"example.com/scaffold-sample/apps/desktop/internal/pages"
)

const inline = "start()"

var files = fstest.MapFS{
	"_shell.html": {Data: []byte(
		`<head><script type="module" src="/assets/app.js"></script></head><script class="x">` + inline + `</script>`,
	)},
	"assets/app.js": {Data: []byte("app()")},
}

func get(t *testing.T, method, target string) *httptest.ResponseRecorder {
	t.Helper()
	api := http.HandlerFunc(func(answer http.ResponseWriter, _ *http.Request) {
		answer.WriteHeader(http.StatusTeapot)
	})
	answers, err := pages.New(files, api)
	if err != nil {
		t.Fatal(err)
	}
	answer := httptest.NewRecorder()
	answers.ServeHTTP(answer, httptest.NewRequest(method, target, http.NoBody))
	return answer
}

func TestEveryAddressOfAScreenGetsThePageThatStartsThem(t *testing.T) {
	for target, want := range map[string]struct {
		status int
		kind   string
	}{
		"/":                {http.StatusOK, "text/html"},
		"/projects/42":     {http.StatusOK, "text/html"},
		"/assets":          {http.StatusOK, "text/html"},
		"/assets/app.js":   {http.StatusOK, "text/javascript"},
		"/assets/gone.js":  {http.StatusNotFound, "text/plain"},
		"/../main.go":      {http.StatusNotFound, "text/plain"},
		"/api/projects":    {http.StatusTeapot, ""},
		"/apiary/projects": {http.StatusOK, "text/html"},
	} {
		answer := get(t, http.MethodGet, target)
		kind := answer.Header().Get("Content-Type")
		if answer.Code != want.status || !strings.HasPrefix(kind, want.kind) {
			t.Errorf("%s: %d %s; want %d %s", target, answer.Code, kind, want.status, want.kind)
		}
	}
	if answer := get(t, http.MethodPost, "/projects"); answer.Code != http.StatusMethodNotAllowed {
		t.Errorf("a page took a change: %d", answer.Code)
	}
}

// Windows has a list of types that every program can change.
func TestAFileHasItsTypeWhateverTheSystemSays(t *testing.T) {
	if err := mime.AddExtensionType(".js", "text/plain"); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = mime.AddExtensionType(".js", "text/javascript; charset=utf-8") })
	kind := get(t, http.MethodGet, "/assets/app.js").Header().Get("Content-Type")
	if kind != "text/javascript; charset=utf-8" {
		t.Errorf("a script comes as %s, and no web view runs it", kind)
	}
}

func TestAFileOfAnUnknownKindIsFoundBeforeTheAppIsMade(t *testing.T) {
	unknown := fstest.MapFS{"_shell.html": files["_shell.html"], "assets/film.xyz": {}}
	_, err := pages.New(unknown, http.NotFoundHandler())
	if err == nil || !strings.Contains(err.Error(), "assets/film.xyz") {
		t.Fatalf("answered %v", err)
	}
}

func TestAPageRunsOnlyWhatBelongsToTheApp(t *testing.T) {
	policy := get(t, http.MethodGet, "/projects").Header().Get("Content-Security-Policy")
	rules := map[string]string{}
	for rule := range strings.SplitSeq(policy, "; ") {
		name, sources, _ := strings.Cut(rule, " ")
		rules[name] = sources
	}
	sum := sha256.Sum256([]byte(inline))
	for name, want := range map[string]string{
		"default-src":     "'self'",
		"script-src":      "'self' 'sha256-" + base64.StdEncoding.EncodeToString(sum[:]) + "'",
		"connect-src":     "",
		"base-uri":        "'none'",
		"form-action":     "'none'",
		"frame-src":       "'none'",
		"frame-ancestors": "'none'",
		"object-src":      "'none'",
	} {
		if rules[name] != want {
			t.Errorf("%s is %q; want %q", name, rules[name], want)
		}
	}
}

func TestAnAppWithoutScreensDoesNotStart(t *testing.T) {
	if _, err := pages.New(fstest.MapFS{}, http.NotFoundHandler()); err == nil {
		t.Fatal("it started")
	}
}
