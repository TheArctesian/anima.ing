package main

import (
	"os"
	"path/filepath"

	winio "github.com/tailscale/go-winio"
	"golang.org/x/sys/windows"
	"golang.org/x/sys/windows/svc"
)

const binary = "sing-box.exe"
const pipeName = `\\.\pipe\ing.anima.exit.v1`

var home string

type windowsRouter struct{ sid string }

func (w windowsRouter) Execute(_ []string, events <-chan svc.ChangeRequest, state chan<- svc.Status) (bool, uint32) {
	state <- svc.Status{State: svc.StartPending}
	acl := "D:P(A;;GA;;;SY)(A;;GRGW;;;" + w.sid + ")"
	listener, err := winio.ListenPipe(pipeName, &winio.PipeConfig{SecurityDescriptor: acl})
	if err != nil {
		return false, 1
	}
	defer listener.Close()
	done := make(chan struct{})
	go func() { accept(listener); close(done) }()
	state <- svc.Status{State: svc.Running, Accepts: svc.AcceptStop | svc.AcceptShutdown}
	for {
		select {
		case <-done:
			return false, 1
		case e := <-events:
			switch e.Cmd {
			case svc.Interrogate:
				state <- e.CurrentStatus
			case svc.Stop, svc.Shutdown:
				state <- svc.Status{State: svc.StopPending}
				listener.Close()
				<-done
				return false, 0
			}
		}
	}
}

func main() {
	if len(os.Args) != 2 {
		os.Exit(2)
	}
	sid, err := windows.StringToSid(os.Args[1])
	if err != nil {
		os.Exit(2)
	}
	path, err := os.Executable()
	if err != nil {
		os.Exit(1)
	}
	home = filepath.Dir(path)
	if svc.Run("AnimaExit", windowsRouter{sid.String()}) != nil {
		os.Exit(1)
	}
}
