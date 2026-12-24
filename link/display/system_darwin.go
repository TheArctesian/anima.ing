package display

import (
	"os"
	"strconv"
)

// caffeinate is the program of macOS for power assertions.
const caffeinate = "/usr/bin/caffeinate"

// heldFor is the time limit of one held caffeinate: -u needs a limit (without one it ends after 5 s), and the
// link starts it again when the limit ends while a session is still open.
const heldFor = "3600"

type macOS struct{}

// System gives the commands of macOS.
func System() Commands { return macOS{} }

// Wake declares that the user is active for 2 s, which turns a sleeping display on.
func (macOS) Wake() error { return run(caffeinate, "-u", "-t", "2") }

// Hold keeps the display and the system from idle sleep and holds the user active (-u) for the whole session:
// a display that is woken by a short assertion only turns off again soon after an unlock. -w ends it with the link.
func (macOS) Hold() (func(), error) {
	return hold(caffeinate, "-d", "-i", "-u", "-t", heldFor, "-w", strconv.Itoa(os.Getpid()))
}
