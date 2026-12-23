package pages

import (
	"log/slog"
	"mime"
	"net/http"
	"slices"
)

// Where the web view says that the pages of the app are: on Linux and macOS, and
// on Windows.
var own = []string{"wails://localhost", "http://wails.localhost"}

const foreign = `{"title":"This request is not from the app","status":403,"code":"not-from-the-app"}`

// onlyFromTheApp keeps the session away from a website that got into the window.
func onlyFromTheApp(next http.Handler) http.Handler {
	return http.HandlerFunc(func(answer http.ResponseWriter, request *http.Request) {
		if !isFromTheApp(request) {
			slog.Warn("a request is not from the app",
				"method", request.Method, "path", request.URL.Path, "origin", request.Header.Get("Origin"))
			refuse(answer, http.StatusForbidden, foreign)
			return
		}
		next.ServeHTTP(answer, request)
	})
}

// A website can leave out who it is, and then the web view does not tell either.
// But it cannot send JSON without its name. What only reads is passed on without
// a name: the website does not get to see the answer.
func isFromTheApp(request *http.Request) bool {
	if origins := request.Header.Values("Origin"); len(origins) > 0 {
		if len(origins) > 1 || !slices.Contains(own, origins[0]) {
			return false
		}
	}
	if onlyReads(request) {
		return true
	}
	kind, _, err := mime.ParseMediaType(request.Header.Get("Content-Type"))
	return err == nil && kind == "application/json"
}

func onlyReads(request *http.Request) bool {
	return request.Method == http.MethodGet || request.Method == http.MethodHead
}
