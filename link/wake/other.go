//go:build !linux && !darwin

package wake

import "errors"

var errNoBind = errors.New("wake: this system does not name the interface of a socket")

// kindOf is unknown: on this system the flags and the name of an interface decide.
func kindOf(string) Kind { return KindUnknown }

// bindInterface is refused: with no named interface the limited broadcast could leave through any interface.
func bindInterface(uintptr, Target) error { return errNoBind }
