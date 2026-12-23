package sandbox

import (
	"errors"
	"os/exec"
	"strings"
	"testing"
)

func TestASystemThatRefusesTheSandboxIsNamedBeforeTheWindowOpens(t *testing.T) {
	refused := func() ([]byte, error) {
		return []byte("bwrap: setting up uid map: Permission denied\n"), &exec.ExitError{}
	}
	works := func() ([]byte, error) { return nil, nil }
	missing := func() ([]byte, error) { return nil, exec.ErrNotFound }
	for _, one := range []struct {
		name, restricted string
		try              func() ([]byte, error)
		stops            bool
	}{
		{"restricted, without a profile", "1\n", refused, true},
		{"restricted, with a profile", "1\n", works, false},
		{"restricted, and no sandbox there", "1\n", missing, false},
		{"not restricted", "0\n", refused, false},
	} {
		err := check(one.restricted, one.try)
		if stops := errors.Is(err, ErrRefused); stops != one.stops {
			t.Errorf("%s: %v", one.name, err)
		}
		if one.stops && !strings.Contains(err.Error(), "setting up uid map") {
			t.Errorf("%s: the reason is missing: %v", one.name, err)
		}
	}
}
