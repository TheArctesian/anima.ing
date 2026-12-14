package androidnode

import (
	"bytes"
	"strings"
	"testing"
)

func TestWorkloadRejectsInvalidRequests(t *testing.T) {
	for _, test := range []struct {
		request string
		code    int
	}{
		{"GET /v1/site HTTP/1.1\r\nContent-Length: 2\r\n", 400},
		{"GET /v1/site/other HTTP/1.1\r\n", 404},
		{"DELETE /v1/site HTTP/1.1\r\n", 404},
		{"GET /v1/linux/gzip HTTP/1.1\r\n", 404},
		{"POST /v1/linux/sh HTTP/1.1\r\n", 404},
		{"POST /v1/linux/sort?option=x HTTP/1.1\r\n", 404},
		{"POST /v1/linux/../gzip HTTP/1.1\r\n", 404},
		{"GET /v1/store/../db HTTP/1.1\r\n", 404},
		{"GET /v1/store/key?x HTTP/1.1\r\n", 404},
		{"GET /v1/store/" + strings.Repeat("x", 65) + " HTTP/1.1\r\n", 404},
		{"POST /v1/sha256 HTTP/1.1\r\nContent-Length: 65537\r\n", 413},
		{"PUT /v1/store/test HTTP/1.1\r\nTransfer-Encoding: chunked\r\n", 400},
		{"GET /v1/store/test HTTP/1.1\r\nContent-Length: 2\r\n", 400},
		{"POST /v1/sha256 HTTP/1.1\r\nContent-Length: 5\r\n", 400},
	} {
		var worker bytes.Buffer
		status, _ := runRequest(strings.NewReader(test.request+"Host: node\r\n\r\n"), &worker)
		if status != test.code || worker.Len() != 0 {
			t.Errorf("request %q returned %d and wrote %d bytes", test.request, status, worker.Len())
		}
	}
}

func TestLinuxJobFrame(t *testing.T) {
	for path, op := range map[string]string{"gzip": "Z", "lines": "L", "sort": "S"} {
		worker := bytes.NewBufferString("\x00\xc8\x00\x00\x00\x02ok")
		req := "POST /v1/linux/" + path + " HTTP/1.1\r\nHost: node\r\nContent-Length: 4\r\n\r\n-x\x00\n"
		status, reply := runRequest(strings.NewReader(req), worker)
		if status != 200 || string(reply) != "ok" || worker.String() != op+"\x00\x00\x00\x00\x04-x\x00\n" {
			t.Errorf("bad %s frame %q, status %d", path, worker.String(), status)
		}
	}
}

func TestSiteFrame(t *testing.T) {
	for method, op := range map[string]string{"GET": "R", "PUT": "W"} {
		worker := bytes.NewBufferString("\x00\xc8\x00\x00\x00\x02ok")
		req := method + " /v1/site HTTP/1.1\r\nHost: node\r\n\r\n"
		status, reply := runRequest(strings.NewReader(req), worker)
		if status != 200 || string(reply) != "ok" || worker.String() != op+"\x00\x00\x00\x00\x00" {
			t.Errorf("bad %s frame %q, status %d", method, worker.String(), status)
		}
	}
}
