//go:build !windows

package main

import (
	"errors"
	"net"
	"os"
	"os/signal"
	"strconv"
	"syscall"
)

const home = "/var/run/anima-exit"
const socket = home + "/control"
const binary = "sing-box"

func serve(uid int) error {
	if os.Geteuid() != 0 || uid < 1 {
		return errors.New("requires root and an operator UID")
	}
	if err := os.MkdirAll(home, 0755); err != nil {
		return err
	}
	if err := os.Remove(socket); err != nil && !os.IsNotExist(err) {
		return err
	}
	l, err := net.Listen("unix", socket)
	if err != nil {
		return err
	}
	defer l.Close()
	if err = os.Chmod(socket, 0600); err != nil {
		return err
	}
	if err = os.Chown(socket, uid, -1); err != nil {
		return err
	}

	signals := make(chan os.Signal, 1)
	signal.Notify(signals, os.Interrupt, syscall.SIGTERM)
	go func() { <-signals; l.Close() }()
	return accept(l)
}

func main() {
	if len(os.Args) != 2 {
		os.Exit(2)
	}
	if os.Args[1] == "idle" {
		if !idle(socket) {
			os.Exit(1)
		}
		return
	}
	uid, err := strconv.Atoi(os.Args[1])
	if err != nil || serve(uid) != nil {
		os.Exit(1)
	}
}
