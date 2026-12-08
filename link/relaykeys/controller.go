// Package relaykeys reports the keys of a hub to the controller of a relay that admits only known keys
// (contracts/hosted-relay-keys.md; HMD-094, HMD-096).
package relaykeys

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"time"

	"github.com/TheArctesian/anima/link/invites"
	"github.com/TheArctesian/anima/link/redacted"
)

// requestLimit is how long a hub waits for the answer of its controller.
const requestLimit = 5 * time.Second

const maxTokenSize = 4096

// Errors of the two options that name a controller. Neither holds the token.
var (
	ErrAddress = errors.New("relaykeys: the controller is an https URL with no user, query or fragment")
	ErrToken   = errors.New("relaykeys: the token file is an absolute path of a file that holds the token of the hub")
)

// Refused means that the controller did not take the keys, so the relay does not admit a new one.
type Refused struct{ status int }

func (r *Refused) Error() string {
	if r.status == 0 {
		return "the relay did not take the key: its controller did not answer"
	}
	return fmt.Sprintf("the relay did not take the key: its controller answered %d", r.status)
}

// Code names the rule for a program, and for the device that asked.
func (*Refused) Code() string { return invites.CodeRelayKeys }

// token is the secret that names a hub to its controller.
type token struct {
	redacted.Secret
	value string
}

// Controller is where a hub reports its keys. The zero value means that no controller is given.
type Controller struct {
	endpoint string
	Token    token
}

// IsZero reports whether no controller is given.
func (c Controller) IsZero() bool { return c.endpoint == "" }

// NewController checks the address of a controller and reads the token of the hub from tokenFile.
func NewController(address, tokenFile string) (Controller, error) {
	endpoint, err := url.Parse(address)
	if err != nil || endpoint.Scheme != "https" || endpoint.Host == "" || endpoint.User != nil ||
		endpoint.RawQuery != "" || endpoint.Fragment != "" {
		return Controller{}, ErrAddress
	}
	secret, err := readToken(tokenFile)
	if err != nil {
		return Controller{}, err
	}
	return Controller{endpoint: endpoint.JoinPath("v1", "relay", "keys").String(), Token: secret}, nil
}

// readToken refuses what an HTTP header cannot carry, so that no later error names the text.
func readToken(path string) (token, error) {
	if !filepath.IsAbs(path) {
		return token{}, ErrToken
	}
	file, err := os.Open(path)
	if err != nil {
		return token{}, fmt.Errorf("%w: %w", ErrToken, err)
	}
	defer file.Close()
	raw, err := io.ReadAll(io.LimitReader(file, maxTokenSize+1))
	text := strings.TrimSpace(string(raw))
	invisible := func(r rune) bool { return r <= ' ' || r > '~' }
	if err != nil || len(raw) > maxTokenSize || text == "" || strings.ContainsFunc(text, invisible) {
		return token{}, ErrToken
	}
	return token{value: text}, nil
}

// put sends one whole list. asked is the wait that a controller with too many reports asked for.
func (c Controller) put(ctx context.Context, client *http.Client, keys []entry) (asked time.Duration, err error) {
	body, err := json.Marshal(report{Keys: keys})
	if err != nil {
		return 0, err
	}
	ctx, cancel := context.WithTimeout(ctx, requestLimit)
	defer cancel()
	request, err := http.NewRequestWithContext(ctx, http.MethodPut, c.endpoint, bytes.NewReader(body))
	if err != nil {
		return 0, &Refused{}
	}
	request.Header.Set("Authorization", "Bearer "+c.Token.value)
	request.Header.Set("Content-Type", "application/json")
	answer, err := client.Do(request)
	if err != nil {
		return 0, &Refused{} // the library's text names the controller; the status says enough
	}
	defer answer.Body.Close()
	_, _ = io.Copy(io.Discard, io.LimitReader(answer.Body, maxTokenSize))
	if answer.StatusCode == http.StatusNoContent {
		return 0, nil
	}
	if seconds, err := strconv.Atoi(answer.Header.Get("Retry-After")); err == nil && seconds > 0 &&
		answer.StatusCode == http.StatusTooManyRequests {
		asked = time.Duration(min(seconds, int(longestAsked/time.Second))) * time.Second
	}
	return asked, &Refused{status: answer.StatusCode}
}

// noRedirect keeps the token from a second address.
func noRedirect(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }
