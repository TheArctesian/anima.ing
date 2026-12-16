package main

import (
	_ "embed"
	"encoding/json"
	"errors"
	"net/netip"
	"reflect"
	"strings"
)

//go:embed tun.json
var base []byte
var errPolicy = errors.New("invalid route policy")

type policy struct {
	Scope      [2]string
	DNS        string
	Apps       []string
	Bypass     []string
	KillSwitch bool
}
type request struct {
	Action string
	Port   uint16
	policy
}

func (p policy) same(other policy) bool { return reflect.DeepEqual(p, other) }

// Only numeric IP ranges, exact process names and a numeric DNS address are
// accepted across the privilege boundary. Never accept a user-supplied profile.
func (p policy) profile(port int) ([]byte, error) {
	if len(p.Bypass) > 32 || len(p.Apps) > 32 {
		return nil, errPolicy
	}
	var config map[string]any
	if err := json.Unmarshal(base, &config); err != nil {
		return nil, err
	}
	config["outbounds"].([]any)[0].(map[string]any)["server_port"] = port
	if p.DNS != "" {
		ip, err := netip.ParseAddr(p.DNS)
		if err != nil || ip.Zone() != "" || !ip.IsGlobalUnicast() || ip.IsPrivate() {
			return nil, errPolicy
		}
		config["dns"].(map[string]any)["servers"].([]any)[0].(map[string]any)["server"] = ip.String()
	}
	ranges, err := p.exclusions()
	if err != nil {
		return nil, err
	}
	route := config["route"].(map[string]any)
	rules := route["rules"].([]any)
	rules[0].(map[string]any)["process_name"] = []string{"anima-link", "anima-link.exe"}
	for _, entry := range []struct {
		key    string
		values []string
	}{{"ip_cidr", ranges}, {"process_name", p.Apps}} {
		if len(entry.values) > 0 {
			rules = append(rules, map[string]any{entry.key: entry.values, "action": "route", "outbound": "transport"})
		}
	}
	route["rules"] = rules
	return json.Marshal(config)
}

func (p policy) exclusions() ([]string, error) {
	ranges := []string{}
	for _, text := range p.Bypass {
		prefix, err := netip.ParsePrefix(text)
		if err != nil {
			ip, e := netip.ParseAddr(text)
			if e != nil || ip.Zone() != "" {
				return nil, errPolicy
			}
			prefix = netip.PrefixFrom(ip, ip.BitLen())
		}
		if prefix.Bits() == 0 {
			return nil, errPolicy
		}
		ranges = append(ranges, prefix.String())
	}
	for _, name := range p.Apps {
		if name == "" || len(name) > 120 || strings.ContainsAny(name, "/\x00\r\n") {
			return nil, errPolicy
		}
	}
	return ranges, nil
}
