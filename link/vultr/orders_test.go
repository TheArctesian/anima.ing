package vultr

import (
	"encoding/base64"
	"encoding/json"
	"errors"
	"io"
	"net/http"
	"os/exec"
	"runtime"
	"strings"
	"testing"
)

type provider struct {
	posts, deletes int
	tag            string
	inventory      string
}

func (p *provider) RoundTrip(req *http.Request) (*http.Response, error) {
	var body string
	switch req.Method {
	case http.MethodPost:
		p.posts++
		var input struct{ Tags []string }
		if err := json.NewDecoder(req.Body).Decode(&input); err != nil {
			return nil, err
		}
		p.tag = input.Tags[0]
		return nil, errors.New("reply lost")
	case http.MethodDelete:
		p.deletes++
		return &http.Response{StatusCode: 204, Body: http.NoBody}, nil
	default:
		if p.inventory != "" {
			body = p.inventory
		} else if req.URL.Path == "/v2/plans" {
			body = `{"plans":[{"id":"vc2-example","monthly_cost":5},{"id":"other","monthly_cost":3}]}`
		} else if req.URL.Path == "/v2/instances" {
			body = `{"instances":[{"id":"test-vm","region":"abc","plan":"vc2-example","tags":["` + p.tag + `"]}]}`
		} else {
			body = `{"available_plans":["vc2-example"]}`
		}
	}
	return &http.Response{StatusCode: 200, Body: io.NopCloser(strings.NewReader(body))}, nil
}

func TestOrderSurvivesLostReply(t *testing.T) {
	cloud := &provider{}
	previous := client.Transport
	client.Transport = cloud
	defer func() { client.Transport = previous }()
	folder := t.TempDir()
	order := Request{Action: "create", Name: "sample", Region: "abc", Plan: "vc2-example", Invite: "anima-invite.1.synthetic", Version: "1.0.1", Digest: strings.Repeat("a", 64), Token: "synthetic"}
	if _, err := order.Run(t.Context(), folder); err == nil || cloud.posts != 0 {
		t.Fatal("purchase without confirmation")
	}
	order.Confirm = "accept-charges"
	if _, err := order.Run(t.Context(), folder); !errors.Is(err, errUncertain) {
		t.Fatal("missing uncertain purchase")
	}
	result, err := order.Run(t.Context(), folder)
	if err != nil || result.(instance).ID != "test-vm" || cloud.posts != 1 {
		t.Fatalf("retry: %v, %d purchases", err, cloud.posts)
	}
	order.Action = "destroy"
	if _, err = order.Run(t.Context(), folder); err == nil || cloud.deletes != 0 {
		t.Fatal("deleted without matching ID")
	}
	order.Confirm = "test-vm"
	order.Label = "other"
	if _, err = order.Run(t.Context(), folder); err == nil || cloud.deletes != 0 {
		t.Fatal("deleted another order")
	}
	order.Label = ""
	if _, err = order.Run(t.Context(), folder); err != nil || cloud.deletes != 1 {
		t.Fatalf("delete: %v", err)
	}
}

func TestBootstrapsFromVerifiedRelease(t *testing.T) {
	r := Request{Token: "provider-secret", Invite: "anima-invite.1.example", Digest: strings.Repeat("a", 64), Version: "1.2.3"}
	cloud, err := r.bootstrap()
	script, decode := base64.StdEncoding.DecodeString(cloud)
	body := string(script)
	if err != nil || decode != nil || strings.Contains(body, r.Token) || strings.Contains(body, "ssh") {
		t.Fatal("unsafe guest configuration")
	}
	for _, part := range []string{"/1.2.3/anima-link", r.Digest, base64.StdEncoding.EncodeToString([]byte(r.Invite + "\n")), "join -state", "device -state", "systemctl enable --now"} {
		if !strings.Contains(body, part) {
			t.Fatal("missing guest setup step")
		}
	}
	if runtime.GOOS != "windows" {
		cmd := exec.Command("/bin/sh", "-n")
		cmd.Stdin = strings.NewReader(body)
		if cmd.Run() != nil {
			t.Fatal("invalid cloud-init script")
		}
	}
	r.Version = "1.2.3; false"
	if _, err := r.bootstrap(); err == nil {
		t.Fatal("accepted untrusted version")
	}
}

func TestPriceCeiling(t *testing.T) {
	previous := client.Transport
	client.Transport = &provider{}
	defer func() { client.Transport = previous }()
	r := Request{Action: "quotes", Region: "abc", Plan: "vc2-example", Ceiling: "499"}
	q, e := r.quotes(t.Context())
	if e != nil || len(q) != 1 || q[0].Monthly != 5 {
		t.Fatal(q, e)
	}
	if r.checkPrice(t.Context()) == nil {
		t.Fatal("over budget")
	}
	r.Ceiling = "500"
	if e = r.checkPrice(t.Context()); e != nil {
		t.Fatal(e)
	}
}

func TestCompleteInventoryForRemoval(t *testing.T) {
	cloud := &provider{}
	previous := client.Transport
	client.Transport = cloud
	defer func() { client.Transport = previous }()
	r := Request{Token: "fake", Confirm: "vm-1", Label: "test"}
	for _, data := range []string{`{}`, `{"instances":[],"meta":{"total":1}}`, `{"instances":[{"id":"vm-1"}],"meta":{"total":1}}`, `{"instances":[{"id":"vm-2","tags":["bound"]}],"meta":{"total":1}}`} {
		cloud.inventory = data
		if _, err := r.absent(t.Context(), order{Tag: "bound"}); err == nil {
			t.Fatal("unproven absence")
		}
	}
	cloud.inventory = `{"instances":[],"meta":{"total":0}}`
	if result, err := r.absent(t.Context(), order{Tag: "bound"}); err != nil || result.Status != "absent" {
		t.Fatal("missing proof")
	}
}
