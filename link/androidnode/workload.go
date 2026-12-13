package androidnode

import (
	"bufio"
	"encoding/binary"
	"fmt"
	"io"
	"net"
	"net/http"
	"path/filepath"
	"regexp"
	"strings"
	"time"
)

// Only the paired link can reach this port. The app owns the other end of
// the Unix socket in its private link folder. Never dial a TCP fallback.
const workloadPort = 47102
const maxValue = 64 * 1024

var storePath = regexp.MustCompile("^/v1/store/([a-zA-Z0-9_-]{1,64})$")

func workloadPath(listener net.Listener) string {
	if listener == nil || listener.Addr().Network() != "unix" {
		return ""
	}
	path := listener.Addr().String()
	name := filepath.Base(path)
	if !strings.HasPrefix(name, "metrics-") {
		return ""
	}
	return filepath.Join(filepath.Dir(path), "work-"+strings.TrimPrefix(name, "metrics-"))
}

func openWorkload(path string) (net.Conn, error) {
	worker, err := net.DialTimeout("unix", path, time.Second)
	if err != nil {
		return nil, err
	}
	client, server := net.Pipe()
	go func() {
		defer server.Close()
		defer worker.Close()
		until := time.Now().Add(5 * time.Second)
		_ = server.SetDeadline(until)
		_ = worker.SetDeadline(until)
		status, body := runRequest(server, worker)
		// A caller may still be writing a rejected body before it reads
		// the response. Drain at most one frame until the reply closes.
		if status >= 400 {
			go func() { _, _ = io.CopyN(io.Discard, server, maxValue+1) }()
		}
		_, _ = fmt.Fprintf(server, "HTTP/1.1 %d %s\r\nContent-Type: application/octet-stream\r\nX-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: %d\r\n\r\n", status, http.StatusText(status), len(body))
		if len(body) > 0 {
			_, _ = server.Write(body)
		}
	}()
	return client, nil
}

// A worker frame is an operation byte, key length byte, big-endian uint32
// value length, ASCII key, then opaque value. No paths or SQL cross the socket.
func runRequest(client io.Reader, worker io.ReadWriter) (int, []byte) {
	req, err := http.ReadRequest(bufio.NewReader(io.LimitReader(client, maxValue+8192)))
	if err != nil || req.ContentLength < 0 || len(req.TransferEncoding) != 0 || req.Header.Get("Expect") != "" {
		return 400, nil
	}
	if req.ContentLength > maxValue {
		return 413, nil
	}
	op, key := operation(req.Method, req.RequestURI)
	if op == 0 {
		return 404, nil
	}
	if (op == 'G' || op == 'D' || op == 'R') && req.ContentLength != 0 {
		return 400, nil
	}
	data, err := io.ReadAll(req.Body)
	if err != nil || int64(len(data)) != req.ContentLength {
		return 400, nil
	}
	frame := []byte{op, byte(len(key))}
	frame = binary.BigEndian.AppendUint32(frame, uint32(len(data)))
	frame = append(frame, key...)
	if _, err := worker.Write(append(frame, data...)); err != nil {
		return 503, nil
	}
	var header [6]byte
	if _, err := io.ReadFull(worker, header[:]); err != nil {
		return 503, nil
	}
	status := int(binary.BigEndian.Uint16(header[:2]))
	length := binary.BigEndian.Uint32(header[2:])
	if length > maxValue || http.StatusText(status) == "" {
		return 502, nil
	}
	result := make([]byte, length)
	if _, err := io.ReadFull(worker, result); err != nil {
		return 503, nil
	}
	return status, result
}

func operation(method, path string) (byte, string) {
	if path == "/v1/site" {
		switch method {
		case http.MethodGet:
			return 'R', ""
		case http.MethodPut:
			return 'W', ""
		}
	}
	if method == http.MethodPost {
		switch path {
		case "/v1/sha256":
			return 'H', ""
		case "/v1/linux/gzip":
			return 'Z', ""
		case "/v1/linux/lines":
			return 'L', ""
		case "/v1/linux/sort":
			return 'S', ""
		}
	}
	match := storePath.FindStringSubmatch(path)
	if match == nil {
		return 0, ""
	}
	switch method {
	case http.MethodGet:
		return 'G', match[1]
	case http.MethodPut:
		return 'P', match[1]
	case http.MethodDelete:
		return 'D', match[1]
	}
	return 0, ""
}
