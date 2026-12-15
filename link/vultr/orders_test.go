package vultr

import (
	"encoding/json"
	"errors"
	"io"
	"net/http"
	"strings"
	"testing"
)

type provider struct {
	posts, deletes int
	tag            string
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
		if req.URL.Path == "/v2/instances" {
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
	order := Request{Action: "create", Name: "sample", Region: "abc", Plan: "vc2-example", SSH: "test-key", Token: "synthetic"}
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
	if _, err = order.Run(t.Context(), folder); err != nil || cloud.deletes != 1 {
		t.Fatalf("delete: %v", err)
	}
}
