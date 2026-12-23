package pages

import (
	"io"
	"log/slog"
	"net/http"
	"net/http/httputil"
	"net/url"
	"time"

	"example.com/scaffold-sample/apps/desktop/internal/session"
)

// The API knows an app by this header: see APP_ORIGINS of the service.
const appOrigin = "Expo-Origin"

const unreachable = `{"title":"The service does not answer","status":502,"code":"api-unreachable"}`

// An answer that is opened as a page can do nothing. What is not from the app has
// no place in its window.
const nothing = "default-src 'none'; frame-ancestors 'none'; sandbox"

// NewAPI passes the requests of the app on to the web app, as the app called
// origin and with its session.
func NewAPI(web *url.URL, origin string, kept *session.Session) http.Handler {
	return onlyFromTheApp(&httputil.ReverseProxy{
		Transport: &http.Transport{
			Proxy:                 http.ProxyFromEnvironment,
			ForceAttemptHTTP2:     true,
			TLSHandshakeTimeout:   10 * time.Second,
			ResponseHeaderTimeout: 30 * time.Second,
			IdleConnTimeout:       90 * time.Second,
		},
		Rewrite: func(request *httputil.ProxyRequest) {
			request.SetURL(web)
			request.Out.Header = http.Header{appOrigin: {origin}}
			// Everything else is between the page and its window: where the page
			// is, its own cookies, and what Wails adds.
			for _, name := range []string{"Accept", "Accept-Language", "Content-Type"} {
				if value := request.In.Header.Get(name); value != "" {
					request.Out.Header.Set(name, value)
				}
			}
			kept.AddTo(request.Out.Header)
		},
		ModifyResponse: func(answer *http.Response) error {
			kept.TakeFrom(answer.Header, onlyReads(answer.Request))
			answer.Header.Set("Content-Security-Policy", nothing)
			answer.Header.Set("X-Content-Type-Options", "nosniff")
			return nil
		},
		ErrorHandler: func(answer http.ResponseWriter, request *http.Request, err error) {
			if request.Context().Err() == nil {
				slog.Error("the web app does not answer", "error", err)
			}
			refuse(answer, http.StatusBadGateway, unreachable)
		},
	})
}

func refuse(answer http.ResponseWriter, status int, problem string) {
	answer.Header().Set("Content-Type", "application/problem+json")
	answer.WriteHeader(status)
	_, _ = io.WriteString(answer, problem)
}
