// The desktop app: a window with the screens of the web app. This file is the
// only one that knows Wails.
package main

import (
	"embed"
	"encoding/json"
	"fmt"
	"io/fs"
	"log/slog"
	"net/http"
	"os"
	"runtime"
	"time"

	"github.com/wailsapp/wails/v3/pkg/application"

	"example.com/scaffold-sample/apps/desktop/internal/address"
	"example.com/scaffold-sample/apps/desktop/internal/keychain"
	"example.com/scaffold-sample/apps/desktop/internal/pages"
	"example.com/scaffold-sample/apps/desktop/internal/sandbox"
	"example.com/scaffold-sample/apps/desktop/internal/session"
)

// The address of the web app. The script `app` puts another one here.
var webOrigin = "http://localhost:3000"

//go:embed app.json
var about []byte

//go:embed all:dist/pages/client
var made embed.FS

// What app.json says about this app.
type identity struct {
	Name string `json:"name"`
	// The system knows the app by this.
	Identifier string `json:"identifier"`
	// The service knows the app by this: one of its APP_ORIGINS.
	Origin string `json:"origin"`
}

func main() {
	if err := run(); err != nil {
		slog.Error("the app cannot start", "error", err)
		os.Exit(1)
	}
}

func run() error {
	var app identity
	if err := json.Unmarshal(about, &app); err != nil {
		return fmt.Errorf("app.json: %w", err)
	}
	answers, err := answersFor(app)
	if err != nil {
		return err
	}
	if err := sandbox.Check(); err != nil {
		return err
	}
	return open(app, answers)
}

func screens() (fs.FS, error) {
	return fs.Sub(made, "dist/pages/client")
}

// answersFor puts together what answers the window.
func answersFor(app identity) (http.Handler, error) {
	web, err := address.Parse(webOrigin)
	if err != nil {
		return nil, err
	}
	files, err := screens()
	if err != nil {
		return nil, err
	}
	kept := session.New(
		// A session belongs to one address: a test version cannot use the real one.
		keychain.Entry{App: app.Identifier, For: web.String()},
		time.Now,
		func(what string, err error) { slog.Warn(what, "error", err) },
	)
	return pages.New(files, pages.NewAPI(web, app.Origin, kept))
}

// assets puts the answers in front of what Wails answers itself. The screens
// need nothing of that, and so no script in a page can reach the system.
func assets(answers http.Handler) application.AssetOptions {
	return application.AssetOptions{
		Handler:    answers,
		Middleware: func(http.Handler) http.Handler { return answers },
	}
}

func open(about identity, answers http.Handler) error {
	var window *application.WebviewWindow
	app := application.New(application.Options{
		Name:   about.Name,
		Assets: assets(answers),
		Mac:    application.MacOptions{ApplicationShouldTerminateAfterLastWindowClosed: true},
		Linux:  application.LinuxOptions{ApplicationID: about.Identifier},
		SingleInstance: &application.SingleInstanceOptions{
			UniqueID: about.Identifier,
			OnSecondInstanceLaunch: func(application.SecondInstanceData) {
				window.Restore()
				window.Focus()
			},
		},
	})
	app.Menu.Set(menu())
	window = app.Window.NewWithOptions(application.WebviewWindowOptions{
		Title:              about.Name,
		Width:              1200,
		Height:             800,
		MinWidth:           360,
		MinHeight:          480,
		URL:                "/",
		UseApplicationMenu: true,
	})
	return app.Run()
}

// menu has the menus of Wails without its help, which opens a website in the window.
func menu() *application.Menu {
	made := application.NewMenu()
	if runtime.GOOS == "darwin" {
		made.AddRole(application.AppMenu)
	}
	for _, role := range []application.Role{
		application.FileMenu, application.EditMenu, application.ViewMenu, application.WindowMenu,
	} {
		made.AddRole(role)
	}
	return made
}
