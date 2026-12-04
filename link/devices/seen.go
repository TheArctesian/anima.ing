package devices

import (
	"time"

	"github.com/TheArctesian/anima/link/tunnel"
)

// The hub link records when a device connected and when it read the notice of a next address. A move to
// a different relay ends by these two times (HMD-080).

// Connected records that the device of key connected now, unless its record is at since or later.
// For a key that is not in the list it does nothing.
func (s *Store) Connected(key tunnel.DeviceKey, since time.Time) error {
	return s.mark(key, since, func(device *Device) *time.Time { return &device.Connected })
}

// ReadNotice records that the device of key read the notice now, unless its record is at since or later.
func (s *Store) ReadNotice(key tunnel.DeviceKey, since time.Time) error {
	return s.mark(key, since, func(device *Device) *time.Time { return &device.Notified })
}

// mark writes the list only when a time changes, so that a busy device does not make a write for each stream.
func (s *Store) mark(key tunnel.DeviceKey, since time.Time, field func(*Device) *time.Time) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	device, known := s.current.holder(key)
	if !known || !field(&device).Before(since) {
		return nil
	}
	*field(&device) = s.now().UTC()
	next := s.current.copy()
	next[device.Key] = device
	return s.save(next)
}
