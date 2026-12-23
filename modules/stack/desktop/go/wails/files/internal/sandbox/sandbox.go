// Package sandbox finds out whether the system lets the web view lock its pages in.
package sandbox

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"strings"
)

// ErrRefused means that this program needs a profile of AppArmor.
var ErrRefused = errors.New("this system lets no program lock its pages in without a profile of AppArmor; " +
	`README.md of the desktop app says under "Ubuntu" how this one gets its own`)

// Ubuntu has this setting since 23.10, and most other systems do not have the file.
const restriction = "/proc/sys/kernel/apparmor_restrict_unprivileged_userns"

// Check says when the web view cannot start its sandbox. WebKitGTK would end the
// whole program then, with a trace of the code instead of the reason.
func Check() error {
	restricted, err := os.ReadFile(restriction)
	if err != nil {
		return nil
	}
	return check(string(restricted), func() ([]byte, error) {
		// What WebKitGTK starts, with the least it can do.
		return exec.Command("/usr/bin/bwrap", "--ro-bind", "/", "/", "/bin/true").CombinedOutput()
	})
}

func check(restricted string, try func() ([]byte, error)) error {
	if strings.TrimSpace(restricted) != "1" {
		return nil
	}
	said, err := try()
	var refused *exec.ExitError
	if !errors.As(err, &refused) {
		return nil
	}
	return fmt.Errorf("%w (%s)", ErrRefused, bytes.TrimSpace(said))
}
