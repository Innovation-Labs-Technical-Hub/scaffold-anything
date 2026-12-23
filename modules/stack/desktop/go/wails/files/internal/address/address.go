// Package address knows where the web app is, which passes every request for
// the API on to it.
package address

import (
	"errors"
	"fmt"
	"net/url"
)

// Parse reads the address of the web app. An address without encryption is
// taken only for this computer: a session must not cross a network in the open.
func Parse(text string) (*url.URL, error) {
	read, err := url.Parse(text)
	if err != nil {
		return nil, fmt.Errorf("the address of the web app: %w", err)
	}
	if read.Hostname() == "" || read.User != nil || read.RawQuery != "" || read.Fragment != "" || (read.Path != "" && read.Path != "/") {
		return nil, fmt.Errorf("the address of the web app has to be like https://example.com, not %q", read.Redacted())
	}
	if read.Scheme != "https" && (read.Scheme != "http" || !isThisComputer(read.Hostname())) {
		return nil, errors.New("the address of the web app has to start with https://")
	}
	return &url.URL{Scheme: read.Scheme, Host: read.Host}, nil
}

func isThisComputer(host string) bool {
	return host == "localhost" || host == "127.0.0.1" || host == "::1"
}
