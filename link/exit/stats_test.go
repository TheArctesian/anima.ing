package exit

import (
	"context"
	"io"
	"net/http"
	"strings"
	"testing"
)

type addressReply struct {
	status int
	body   string
	calls  int
}

func (r *addressReply) RoundTrip(req *http.Request) (*http.Response, error) {
	r.calls++
	return &http.Response{Request: req, StatusCode: r.status, Header: http.Header{"Location": {"https://other.invalid/"}}, Body: io.NopCloser(strings.NewReader(r.body))}, nil
}

func TestExitAddress(t *testing.T) {
	for _, tc := range []struct {
		status     int
		body, want string
	}{
		{200, "1.1.1.1\n", "1.1.1.1"},
		{200, "2606:4700:4700::1111", "2606:4700:4700::1111"},
		{200, "127.0.0.1", ""},
		{200, "<html>error", ""},
		{200, "1.1.1.1" + strings.Repeat(" ", 64), ""},
		{302, "1.1.1.1", ""},
		{500, "1.1.1.1", ""},
	} {
		reply := &addressReply{status: tc.status, body: tc.body}
		if got := lookupAddress(context.Background(), reply); got != tc.want || reply.calls != 1 {
			t.Errorf("status %d body %q got %q after %d requests", tc.status, tc.body, got, reply.calls)
		}
	}
}
