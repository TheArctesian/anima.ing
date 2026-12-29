package invites

import (
	"errors"
	"io"
	"sync"
	"time"

	"github.com/TheArctesian/anima/link/devices"
	"github.com/TheArctesian/anima/link/statedir"
	"github.com/TheArctesian/anima/link/tunnel"
)

const fileName = "invites.json"

// Store holds a hub's open invites; each change is on disk before the call returns.
type Store struct {
	dir *statedir.Dir

	mu      sync.Mutex
	current book
}

// Open reads the open invites from the state directory.
func Open(dir *statedir.Dir) (*Store, error) {
	var saved []Record
	if err := dir.Read(fileName, &saved); err != nil && !errors.Is(err, statedir.ErrAbsent) {
		return nil, err
	}
	current := book{}
	for _, record := range saved {
		current[record.Key] = record
	}
	return &Store{dir: dir, current: current}, nil
}

// Make makes an invite; the store keeps only the public half of its temporary key.
func (s *Store) Make(hub tunnel.Address, name string, now time.Time, random io.Reader) (Invite, Record, error) {
	return s.make(hub, Record{Name: name, Expires: now.Add(Life)}, now, random)
}

// MakeUntil makes an invite that ends at record.Expires, at most Life from now.
func (s *Store) MakeUntil(hub tunnel.Address, record Record, now time.Time, random io.Reader) (Invite, Record, error) {
	if !record.Expires.After(now) || record.Expires.After(now.Add(Life)) {
		return Invite{}, Record{}, ErrBadInvite
	}
	return s.make(hub, record, now, random)
}

// MakeExit fixes the enrollment deadline and the peer lifetime to one order.
func (s *Store) MakeExit(hub tunnel.Address, record Record, now time.Time, random io.Reader) (Invite, Record, error) {
	if record.ExitOrder == "" {
		return Invite{}, Record{}, ErrBadInvite
	}
	return s.MakeUntil(hub, record, now, random)
}

func (s *Store) make(hub tunnel.Address, record Record, now time.Time, random io.Reader) (Invite, Record, error) {
	name := record.Name
	if name != "" {
		if err := devices.ValidName(name); err != nil {
			return Invite{}, Record{}, err
		}
	}
	invite, err := newInvite(hub, random)
	if err != nil {
		return Invite{}, Record{}, err
	}
	record.Key = invite.TemporaryKey().Public()
	s.mu.Lock()
	defer s.mu.Unlock()
	if err := s.save(s.current.with(record, now)); err != nil {
		return Invite{}, Record{}, err
	}
	return invite, record, nil
}

// Admits reports whether a key is the temporary key of an open invite.
func (s *Store) Admits(key tunnel.DeviceKey, now time.Time) bool {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.current.open(key, now)
}

// Cancel ends the open invite whose temporary key has the fingerprint id.
func (s *Store) Cancel(id string, now time.Time) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	for _, record := range s.current.openAt(now) {
		if record.Key.Fingerprint() == id {
			next, _, err := s.current.without(record.Key, now)
			if err != nil {
				return err
			}
			return s.save(next)
		}
	}
	return ErrNotOpen
}

// Use ends an open invite; only the first call succeeds, even when the caller then fails (LNK-003).
func (s *Store) Use(key tunnel.DeviceKey, now time.Time) (Record, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	next, record, err := s.current.without(key, now)
	if err != nil {
		return Record{}, err
	}
	return record, s.save(next.keeping(func(each Record) bool { return now.Before(each.Expires) }))
}

// All returns the invites that are open now, the first to expire first.
func (s *Store) All(now time.Time) []Record {
	s.mu.Lock()
	defer s.mu.Unlock()
	return s.current.openAt(now)
}

func (s *Store) save(next book) error {
	if err := s.dir.Write(fileName, next.all()); err != nil {
		return err
	}
	s.current = next
	return nil
}
