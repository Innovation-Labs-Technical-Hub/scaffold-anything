package pages

import (
	"bytes"
	"crypto/sha256"
	"encoding/base64"
	"strings"
)

// policyFor lets the page run the scripts of this app and the ones written in
// the page itself, and reach nothing but this app.
func policyFor(page []byte) string {
	scripts := []string{"'self'"}
	for _, script := range scriptsIn(page) {
		sum := sha256.Sum256(script)
		scripts = append(scripts, "'sha256-"+base64.StdEncoding.EncodeToString(sum[:])+"'")
	}
	return strings.Join([]string{
		"default-src 'self'",
		"script-src " + strings.Join(scripts, " "),
		"style-src 'self' 'unsafe-inline'",
		"img-src 'self' data:",
		"base-uri 'none'",
		"form-action 'none'",
		"frame-src 'none'",
		// Another website could show the app, and have the user click in it.
		"frame-ancestors 'none'",
		"object-src 'none'",
	}, "; ")
}

// scriptsIn finds what is written between the tags of a script. A script ends
// at the first closing tag, whatever stands around it.
func scriptsIn(page []byte) [][]byte {
	var found [][]byte
	for {
		_, rest, isThere := bytes.Cut(page, []byte("<script"))
		if !isThere {
			return found
		}
		_, rest, _ = bytes.Cut(rest, []byte(">"))
		script, after, _ := bytes.Cut(rest, []byte("</script>"))
		if len(script) > 0 {
			found = append(found, script)
		}
		page = after
	}
}
