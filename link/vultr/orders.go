package vultr

import (
	"context"
	"crypto/rand"
	"encoding/hex"
	"encoding/json"
	"errors"
	"net/http"
	"os"
	"path/filepath"
	"slices"
)

type order struct{ Region, Plan, Tag, Label string }

func record(path string, r Request) (order, bool, error) {
	var nonce [12]byte
	rand.Read(nonce[:])
	saved := order{r.Region, r.Plan, "anima-exit-" + hex.EncodeToString(nonce[:]), r.Label}
	file, err := os.OpenFile(path, os.O_CREATE|os.O_EXCL|os.O_WRONLY, 0600)
	if errors.Is(err, os.ErrExist) {
		previous, readErr := load(path)
		if readErr != nil || previous.Region != r.Region || previous.Plan != r.Plan || previous.Label != r.Label {
			return order{}, false, errors.New("order name already used")
		}
		return previous, false, nil
	}
	if err != nil {
		return order{}, false, errors.New("cannot reserve order")
	}
	defer file.Close()
	if json.NewEncoder(file).Encode(saved) != nil || file.Sync() != nil {
		return order{}, false, errors.New("cannot save order")
	}
	return saved, true, nil
}

func load(path string) (order, error) {
	var saved order
	raw, err := os.ReadFile(path)
	if err != nil || json.Unmarshal(raw, &saved) != nil || saved.Tag == "" {
		return order{}, errors.New("order not found")
	}
	return saved, nil
}

func (r Request) find(ctx context.Context, saved order) (instance, error) {
	reply, err := r.list(ctx, "instances")
	if err != nil {
		return instance{}, err
	}
	var found instance
	for _, vm := range reply.Instances {
		if !slices.Contains(vm.Tags, saved.Tag) {
			continue
		}
		if found.ID != "" || vm.Region != saved.Region || vm.Plan != saved.Plan {
			return instance{}, errUncertain
		}
		found = vm
	}
	if !identifier.MatchString(found.ID) {
		return instance{}, errUncertain
	}
	return found, nil
}

func (r Request) create(ctx context.Context, path string) (instance, error) {
	if r.Confirm != "accept-charges" || r.Token == "" {
		return instance{}, errInput
	}
	if _, err := r.bootstrap(); err != nil {
		return instance{}, err
	}
	plans, err := r.plans(ctx)
	if err != nil {
		return instance{}, err
	}
	if !slices.Contains(plans, r.Plan) {
		return instance{}, errors.New("plan unavailable in this region")
	}
	if err = r.checkPrice(ctx); err != nil {
		return instance{}, err
	}
	saved, fresh, err := record(path, r)
	if err != nil {
		return instance{}, err
	}
	if !fresh {
		return r.find(ctx, saved)
	}
	return r.purchase(ctx, saved.Tag)
}

// Run lists public capacity or reconciles one named order. A retry never
// submits a second purchase, even after losing the first HTTP reply.
func (r Request) Run(ctx context.Context, folder string) (any, error) {
	switch r.Action {
	case "regions":
		reply, err := r.list(ctx, "regions")
		return reply.Regions, err
	case "quotes":
		return r.quotes(ctx)
	case "plans":
		return r.plans(ctx)
	}
	if !identifier.MatchString(r.Name) || folder == "" {
		return nil, errInput
	}
	if os.MkdirAll(folder, 0700) != nil {
		return nil, errors.New("cannot open order directory")
	}
	path := filepath.Join(folder, r.Name+".json")
	if r.Action == "create" {
		return r.create(ctx, path)
	}
	return r.manage(ctx, path)
}

func (r Request) manage(ctx context.Context, path string) (instance, error) {
	if r.Action != "status" && r.Action != "destroy" && r.Action != "absent" {
		return instance{}, errInput
	}
	saved, err := load(path)
	if err != nil {
		return instance{}, err
	}
	if r.Label != "" && r.Label != saved.Label {
		return instance{}, errUncertain
	}
	if r.Action == "absent" {
		return r.absent(ctx, saved)
	}
	vm, err := r.find(ctx, saved)
	if err != nil {
		return instance{}, err
	}
	if r.Action == "destroy" {
		if vm.ID != r.Confirm {
			return instance{}, errors.New("confirm deletion with the matching instance ID")
		}
		if _, err = r.call(ctx, http.MethodDelete, "instances/"+vm.ID, nil); err != nil {
			return instance{}, err
		}
		vm.Status = "deletion requested"
	}
	return vm, nil
}

// Require one complete inventory, including an explicit count. A missing
// tag alone or a failed status lookup is never proof of removal.
func (r Request) absent(ctx context.Context, saved order) (instance, error) {
	if !identifier.MatchString(r.Confirm) || r.Label == "" {
		return instance{}, errInput
	}
	data, err := r.call(ctx, http.MethodGet, "instances?per_page=500", nil)
	if err != nil || data.Instances == nil || data.Meta.Total == nil ||
		*data.Meta.Total != len(data.Instances) || data.Meta.Links.Next != "" {
		return instance{}, errUncertain
	}
	seen := make(map[string]bool)
	for _, vm := range data.Instances {
		if !identifier.MatchString(vm.ID) || seen[vm.ID] || vm.ID == r.Confirm || slices.Contains(vm.Tags, saved.Tag) {
			return instance{}, errUncertain
		}
		seen[vm.ID] = true
	}
	return instance{ID: r.Confirm, Region: saved.Region, Plan: saved.Plan, Status: "absent"}, nil
}
