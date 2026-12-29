//go:build !linux && !darwin && !windows

package display

// System gives no commands: on this system the link keeps nothing awake.
func System() Commands { return nil }
