// Package vultr rents exit hosts in the operator's account.
package vultr

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"regexp"
	"strings"
	"time"
)

var (
	errInput     = errors.New("check the order name, region, release and plan")
	errUncertain = errors.New("check the order tag in Vultr before placing another order")
	identifier   = regexp.MustCompile("^[a-z0-9-]{1,64}$")
	client       = &http.Client{Timeout: 25 * time.Second, CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }}
)

// Request is read only from stdin. The token never enters an order file.
type Request struct {
	Action  string
	Token   string
	Name    string
	Region  string
	Plan    string
	Invite  string
	Version string
	Digest  string
	Confirm string
	Ceiling string
	Label   string
}

type region struct {
	ID      string `json:"id"`
	Country string `json:"country"`
	City    string `json:"city"`
}
type instance struct {
	ID     string   `json:"id"`
	Region string   `json:"region"`
	Plan   string   `json:"plan"`
	IP     string   `json:"main_ip"`
	Status string   `json:"status"`
	Tags   []string `json:"tags"`
}
type page struct {
	Plans     []quote    `json:"plans"`
	Regions   []region   `json:"regions"`
	Instances []instance `json:"instances"`
	Available []string   `json:"available_plans"`
	Instance  instance   `json:"instance"`
	Meta      struct {
		Total *int `json:"total"`
		Links struct {
			Next string `json:"next"`
		} `json:"links"`
	} `json:"meta"`
}

func (r Request) call(ctx context.Context, method, path string, body io.Reader) (page, error) {
	var result page
	req, err := http.NewRequestWithContext(ctx, method, "https://api.vultr.com/v2/"+path, body)
	if err != nil {
		return result, errInput
	}
	if strings.HasPrefix(path, "instances") {
		if r.Token == "" {
			return result, errors.New("a Vultr token is required")
		}
		req.Header.Set("Authorization", "Bearer "+r.Token)
	}
	if body != nil {
		req.Header.Set("Content-Type", "application/json")
	}
	response, err := client.Do(req)
	if err != nil {
		return result, errors.New("cannot reach Vultr")
	}
	defer response.Body.Close()
	if response.StatusCode < 200 || response.StatusCode >= 300 {
		return result, fmt.Errorf("request to Vultr returned HTTP %d", response.StatusCode)
	}
	if response.StatusCode != 204 && json.NewDecoder(io.LimitReader(response.Body, 8<<20)).Decode(&result) != nil {
		return result, errors.New("invalid Vultr reply")
	}
	return result, nil
}

func (r Request) list(ctx context.Context, kind string) (page, error) {
	var all page
	for query := "?per_page=500"; query != ""; {
		if !strings.HasPrefix(query, "?") {
			return page{}, errors.New("invalid Vultr pagination")
		}
		part, err := r.call(ctx, http.MethodGet, kind+query, nil)
		if err != nil {
			return page{}, err
		}
		all.Plans = append(all.Plans, part.Plans...)
		all.Regions = append(all.Regions, part.Regions...)
		all.Instances = append(all.Instances, part.Instances...)
		query = part.Meta.Links.Next
	}
	return all, nil
}

func (r Request) plans(ctx context.Context) ([]string, error) {
	if !identifier.MatchString(r.Region) {
		return nil, errInput
	}
	reply, err := r.call(ctx, http.MethodGet, "regions/"+r.Region+"/availability", nil)
	if err != nil {
		return nil, err
	}
	plans := []string{}
	for _, id := range reply.Available {
		family, _, _ := strings.Cut(id, "-")
		if family != "vc2" && family != "vhf" && family != "vhp" && family != "voc" {
			continue
		}
		if !strings.HasSuffix(id, "-free") && !strings.HasSuffix(id, "-v6") {
			plans = append(plans, id)
		}
	}
	return plans, nil
}

func (r Request) purchase(ctx context.Context, tag string) (instance, error) {
	cloud, err := r.bootstrap()
	if err != nil {
		return instance{}, err
	}
	payload, err := json.Marshal(map[string]any{"region": r.Region, "plan": r.Plan, "os_id": 2625, "user_data": cloud, "label": tag, "tags": []string{tag}, "enable_ipv6": true})
	if err != nil {
		return instance{}, errInput
	}
	reply, err := r.call(ctx, http.MethodPost, "instances", bytes.NewReader(payload))
	if err != nil || reply.Instance.ID == "" {
		return instance{}, errUncertain
	}
	return reply.Instance, nil
}
