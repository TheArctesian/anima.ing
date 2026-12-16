package vultr

import (
	"context"
	"errors"
	"math"
	"slices"
	"strconv"
)

type quote struct {
	ID      string  `json:"id"`
	Monthly float64 `json:"monthly_cost"`
}

func (r Request) quotes(ctx context.Context) ([]quote, error) {
	ids, err := r.plans(ctx)
	if err != nil {
		return nil, err
	}
	catalog, err := r.list(ctx, "plans")
	if err != nil {
		return nil, err
	}
	available := []quote{}
	for _, q := range catalog.Plans {
		if q.Monthly > 0 && slices.Contains(ids, q.ID) {
			available = append(available, q)
		}
	}
	return available, nil
}

// Desktop orders carry the confirmed maximum monthly plan price in US cents.
func (r Request) checkPrice(ctx context.Context) error {
	if r.Ceiling == "" {
		return nil
	}
	cents, err := strconv.ParseUint(r.Ceiling, 10, 32)
	if err != nil || cents == 0 {
		return errInput
	}
	catalog, err := r.list(ctx, "plans")
	if err != nil {
		return err
	}
	for _, q := range catalog.Plans {
		if q.ID == r.Plan && q.Monthly > 0 && math.Round(q.Monthly*100) <= float64(cents) {
			return nil
		}
	}
	return errors.New("plan price changed or above limit, refresh before ordering")
}
