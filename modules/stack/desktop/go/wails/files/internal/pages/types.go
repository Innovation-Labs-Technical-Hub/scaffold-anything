package pages

import (
	"fmt"
	"io/fs"
	"path"
)

// types has the type of every kind of file that the screens are made of. Go would
// ask the system, and on Windows any program can change that answer. A web view
// runs no script that comes with the type of something else.
var types = map[string]string{
	".css":   "text/css; charset=utf-8",
	".gif":   "image/gif",
	".html":  "text/html; charset=utf-8",
	".ico":   "image/x-icon",
	".jpg":   "image/jpeg",
	".js":    "text/javascript; charset=utf-8",
	".json":  "application/json",
	".png":   "image/png",
	".svg":   "image/svg+xml",
	".txt":   "text/plain; charset=utf-8",
	".wasm":  "application/wasm",
	".webp":  "image/webp",
	".woff2": "font/woff2",
}

// allHaveTypes looks at every file once. The tests start the app with its real
// screens, so a new kind of file is found there and not by a user.
func allHaveTypes(files fs.FS) error {
	return fs.WalkDir(files, ".", func(name string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() {
			return err
		}
		if types[path.Ext(name)] == "" {
			return fmt.Errorf("%s: internal/pages/types.go has no type for this kind of file", name)
		}
		return nil
	})
}
