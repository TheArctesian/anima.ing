//go:build !linux && !darwin

package display

// System gives no commands: on this system the link keeps nothing awake.
func System() Commands { return nil }
