package relaykeys_test

import (
	"bytes"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"sync"
	"testing"
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
	"github.com/TheArctesian/anima/link/tunnel/testbed"
)

const (
	hubToken = "token-of-the-test-hub"
	greeting = "the hub answers"
	days     = 24 * time.Hour
)

// The controller of the tests is one HTTPS server. It is set before any client runs, so that the test
// trusts its certificate with no hook in the program.
var (
	controllerURL string
	serving       *controller
)

func TestMain(m *testing.M) {
	server := httptest.NewTLSServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) { serving.serve(w, r) }))
	controllerURL = server.URL
	http.DefaultTransport = server.Client().Transport
	testbed.Main(m)
}

type listed struct {
	Key   tunnel.DeviceKey `json:"key"`
	Kind  string           `json:"kind"`
	Until time.Time        `json:"until"`
}

// controller keeps the last list that it took, and is what the verifying relay asks.
type controller struct {
	// saved reports whether the hub already holds a device key; early are the keys it reported before that.
	saved   func(tunnel.DeviceKey) bool
	early   map[tunnel.DeviceKey]bool
	mu      sync.Mutex
	keys    map[tunnel.DeviceKey]listed
	down    bool
	taken   int
	refused int
}

func (c *controller) serve(w http.ResponseWriter, r *http.Request) {
	var body struct {
		Keys []listed `json:"keys"`
	}
	decoder := json.NewDecoder(r.Body)
	decoder.DisallowUnknownFields()
	switch {
	case r.Method != http.MethodPut || r.URL.Path != "/v1/relay/keys":
		w.WriteHeader(http.StatusNotFound)
		return
	case r.Header.Get("Authorization") != "Bearer "+hubToken:
		w.WriteHeader(http.StatusUnauthorized)
		return
	case decoder.Decode(&body) != nil:
		w.WriteHeader(http.StatusBadRequest)
		return
	}
	c.mu.Lock()
	defer c.mu.Unlock()
	if c.down {
		c.refused++
		w.WriteHeader(http.StatusServiceUnavailable)
		return
	}
	c.taken++
	c.keys = map[tunnel.DeviceKey]listed{}
	for _, key := range body.Keys {
		c.keys[key.Key] = key
		if key.Kind == "device" && !c.saved(key.Key) {
			c.early[key.Key] = true
		}
	}
	w.WriteHeader(http.StatusNoContent)
}

// toldFirst reports whether the controller took a key before the hub saved it (HMD-096).
func (c *controller) toldFirst(key tunnel.DeviceKey) bool {
	c.mu.Lock()
	defer c.mu.Unlock()
	return c.early[key]
}

func (c *controller) admits(key tunnel.DeviceKey) bool {
	c.mu.Lock()
	defer c.mu.Unlock()
	_, held := c.keys[key]
	return held
}

func (c *controller) counts() (taken, refused int) {
	c.mu.Lock()
	defer c.mu.Unlock()
	return c.taken, c.refused
}

// kinds is the number of held keys of each kind; "until" counts the keys that have an end.
func (c *controller) kinds() map[string]int {
	c.mu.Lock()
	defer c.mu.Unlock()
	count := map[string]int{}
	for _, key := range c.keys {
		count[key.Kind]++
		if !key.Until.IsZero() {
			count["until"]++
		}
	}
	return count
}

func (c *controller) stop(down bool) {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.down = down
}

type clock struct {
	mu  sync.Mutex
	now time.Time
}

func (c *clock) Now() time.Time {
	c.mu.Lock()
	defer c.mu.Unlock()
	return c.now
}

func (c *clock) advance(d time.Duration) {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.now = c.now.Add(d)
}

type output struct {
	mu   sync.Mutex
	text bytes.Buffer
}

func (o *output) Write(p []byte) (int, error) {
	o.mu.Lock()
	defer o.mu.Unlock()
	return o.text.Write(p)
}

func (o *output) String() string {
	o.mu.Lock()
	defer o.mu.Unlock()
	return o.text.String()
}
