package display

import "os"

type linux struct{ hyprland bool }

// System gives the commands of Linux: a systemd-inhibit lock, and on Hyprland the monitors turned on.
func System() Commands {
	return linux{hyprland: os.Getenv("HYPRLAND_INSTANCE_SIGNATURE") != ""}
}

// Wake turns the monitors on under Hyprland. Other desktops wake the display at the input of the session.
func (l linux) Wake() error {
	if !l.hyprland {
		return nil
	}
	return run("hyprctl", "dispatch", "dpms", "on")
}

// Hold blocks idle and sleep with a child that waits for its input, which closes with the link.
func (linux) Hold() (func(), error) {
	return hold("systemd-inhibit", "--what=idle:sleep", "--mode=block", "--who=Anima link",
		"--why=A remote display session is open", "cat")
}
