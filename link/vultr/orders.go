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

type order struct{ Region, Plan, SSH, Tag string }

func record(path string, r Request) (order, bool, error) {
	var nonce [12]byte
	rand.Read(nonce[:])
	saved := order{r.Region, r.Plan, r.SSH, "anima-exit-" + hex.EncodeToString(nonce[:])}
	file, err := os.OpenFile(path, os.O_CREATE|os.O_EXCL|os.O_WRONLY, 0600)
	if errors.Is(err, os.ErrExist) {
		previous, readErr := load(path)
		if readErr != nil || previous.Region != r.Region || previous.Plan != r.Plan || previous.SSH != r.SSH {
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
	if r.Confirm != "accept-charges" || r.Token == "" || !identifier.MatchString(r.SSH) {
		return instance{}, errInput
	}
	plans, err := r.plans(ctx)
	if err != nil {
		return instance{}, err
	}
	if !slices.Contains(plans, r.Plan) {
		return instance{}, errors.New("plan unavailable in this region")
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
	if r.Action != "status" && r.Action != "destroy" {
		return nil, errInput
	}
	saved, err := load(path)
	if err != nil {
		return nil, err
	}
	vm, err := r.find(ctx, saved)
	if err != nil {
		return nil, err
	}
	if r.Action == "destroy" {
		if vm.ID != r.Confirm {
			return nil, errors.New("confirm deletion with the matching instance ID")
		}
		if _, err = r.call(ctx, http.MethodDelete, "instances/"+vm.ID, nil); err != nil {
			return nil, err
		}
		vm.Status = "deletion requested"
	}
	return vm, nil
}
