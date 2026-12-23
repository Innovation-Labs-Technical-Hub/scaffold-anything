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

// NewAPI passes requests on to the web app, as the app called origin and with
// its session.
func NewAPI(web *url.URL, origin string, kept *session.Session) http.Handler {
	return &httputil.ReverseProxy{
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
			kept.TakeFrom(answer.Header)
			return nil
		},
		ErrorHandler: func(answer http.ResponseWriter, request *http.Request, err error) {
			if request.Context().Err() == nil {
				slog.Error("the web app does not answer", "error", err)
			}
			answer.Header().Set("Content-Type", "application/problem+json")
			answer.WriteHeader(http.StatusBadGateway)
			_, _ = io.WriteString(answer, unreachable)
		},
	}
}
