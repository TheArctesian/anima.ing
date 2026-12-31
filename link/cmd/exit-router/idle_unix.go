//go:build !windows

package main

import (
	"bufio"
	"errors"
	"io"
	"net"
	"os"
	"syscall"
	"time"
)

// idle asks the service at the socket whether it holds no adapter. The installer runs it after
// the authorization, because a VPN can start while the prompt is open. No service counts as idle.
func idle(path string) bool {
	c, err := net.DialTimeout("unix", path, 3*time.Second)
	if err != nil {
		return errors.Is(err, os.ErrNotExist) || errors.Is(err, syscall.ECONNREFUSED)
	}
	defer c.Close()
	c.SetDeadline(time.Now().Add(6 * time.Second))
	if _, err = io.WriteString(c, "{\"action\":\"status\"}\n"); err != nil {
		return false
	}
	answer, err := bufio.NewReader(c).ReadString('\n')
	return err == nil && answer == "idle\n"
}
