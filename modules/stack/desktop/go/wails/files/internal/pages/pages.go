// Package pages answers what the window asks for: the files of the screens,
// and the API behind the web app.
package pages

import (
	"fmt"
	"io/fs"
	"net/http"
	"path"
	"strings"
)

// The page that every address of the app starts with; its scripts then show
// the right screen.
const shell = "_shell.html"

// New answers for the files, and passes what is below /api/ on to api.
func New(files fs.FS, api http.Handler) (http.Handler, error) {
	page, err := fs.ReadFile(files, shell)
	if err != nil {
		return nil, fmt.Errorf("the screens are missing: %w", err)
	}
	if err := allHaveTypes(files); err != nil {
		return nil, err
	}
	policy := policyFor(page)
	served := http.FileServerFS(files)
	return http.HandlerFunc(func(answer http.ResponseWriter, request *http.Request) {
		if strings.HasPrefix(request.URL.Path, "/api/") {
			api.ServeHTTP(answer, request)
			return
		}
		header := answer.Header()
		header.Set("X-Content-Type-Options", "nosniff")
		if request.Method != http.MethodGet && request.Method != http.MethodHead {
			http.Error(answer, "only the API takes this", http.StatusMethodNotAllowed)
			return
		}
		if isFile(files, request.URL.Path) {
			header.Set("Content-Type", types[path.Ext(request.URL.Path)])
			served.ServeHTTP(answer, request)
			return
		}
		// A missing script must not be answered with a page.
		if path.Ext(request.URL.Path) != "" {
			http.NotFound(answer, request)
			return
		}
		header.Set("Content-Type", "text/html; charset=utf-8")
		header.Set("Content-Security-Policy", policy)
		header.Set("Referrer-Policy", "no-referrer")
		// When this fails, the window is gone and nobody is left to tell.
		_, _ = answer.Write(page)
	}), nil
}

func isFile(files fs.FS, address string) bool {
	name := strings.TrimPrefix(path.Clean(address), "/")
	if name == shell || !fs.ValidPath(name) {
		return false
	}
	found, err := fs.Stat(files, name)
	return err == nil && found.Mode().IsRegular()
}
