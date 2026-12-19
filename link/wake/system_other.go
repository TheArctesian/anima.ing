//go:build !linux

package wake

// kindOf is unknown: on this system the flags and the name of an interface decide.
func kindOf(string) Kind { return KindUnknown }
