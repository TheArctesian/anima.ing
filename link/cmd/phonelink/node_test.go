package main

import (
	"bufio"
	"fmt"
	"net/http"
	"testing"

	"github.com/TheArctesian/anima/link/androidnode"
	"github.com/TheArctesian/anima/link/devicelink"
)

func TestAndroidService(t *testing.T) {
	var config devicelink.Config
	androidnode.Enable(&config)
	if config.PermitPort(47101) == nil || config.PermitPort(22) != nil {
		t.Fatal("unexpected port grant")
	}
	if _, err := config.Service(22); err == nil {
		t.Fatal("unexpected access to another service")
	}
	for request, want := range map[string]int{"GET /health": 204, "HEAD /health": 204, "POST /health": 404, "GET /": 404} {
		conn, err := config.Service(47101)
		if err != nil {
			t.Fatal(err)
		}
		if _, err = fmt.Fprintf(conn, "%s HTTP/1.1\r\nHost: node\r\n\r\n", request); err != nil {
			t.Fatal(err)
		}
		response, err := http.ReadResponse(bufio.NewReader(conn), nil)
		if err != nil {
			t.Fatal(err)
		}
		response.Body.Close()
		conn.Close()
		if response.StatusCode != want {
			t.Errorf("%s got %d", request, response.StatusCode)
		}
	}
}
