package main

/*
#cgo LDFLAGS: -framework UIKit
#include <stdint.h>
void watchForeground(void);
uint64_t foregroundEpoch(void);
*/
import "C"

import (
	"github.com/TheArctesian/anima/link/devicelink"
	"github.com/TheArctesian/anima/link/iosnode"
	"time"
)

var worker *iosnode.Session

func init() {
	attachWorker = func(config *devicelink.Config) {
		C.watchForeground()
		worker = iosnode.Attach(config, func() uint64 { return uint64(C.foregroundEpoch()) })
	}
	stopWorker = func() {
		if worker != nil {
			worker.Set(time.Time{})
			worker = nil
		}
	}
}

// AnimaLinkJobs uses the current link's unique socket as a session binding.
// Negative expiry reads status. Zero revokes consent.
//
//export AnimaLinkJobs
func AnimaLinkJobs(socket *C.char, expiry C.longlong) C.int {
	guard.Lock()
	defer guard.Unlock()
	if running == nil || worker == nil {
		return 0
	}
	if expiry > 0 && (metricsPath == "" || C.GoString(socket) != metricsPath) {
		return 0
	}
	if expiry >= 0 {
		worker.Set(time.UnixMilli(int64(expiry)))
	}
	if worker.Enabled() {
		return 1
	}
	return 0
}
