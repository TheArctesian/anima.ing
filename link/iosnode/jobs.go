// Package iosnode runs bounded, in-memory jobs for one foreground link session.
package iosnode

import (
	"crypto/sha256"
	"encoding/base64"
	"encoding/hex"
	"encoding/json"
	"sort"
	"strconv"
	"strings"
	"time"

	"github.com/google/uuid"
)

type request struct {
	ID    string   `json:"id"`
	Steps []string `json:"steps"`
	Input string   `json:"input"`
}
type receipt struct {
	ID        string   `json:"id"`
	Steps     []string `json:"steps"`
	State     string   `json:"state"`
	Completed int      `json:"completed"`
	Output    string   `json:"output"`
}

func transform(step, input string) (string, bool) {
	switch step {
	case "upper":
		return strings.ToUpper(input), true
	case "lower":
		return strings.ToLower(input), true
	case "lines":
		return strconv.Itoa(strings.Count(input, "\n")) + "\n", true
	case "words":
		return strconv.Itoa(len(strings.Fields(input))) + "\n", true
	case "bytes":
		return strconv.Itoa(len(input)) + "\n", true
	case "sha256":
		sum := sha256.Sum256([]byte(input))
		return hex.EncodeToString(sum[:]) + "\n", true
	case "base64":
		return base64.StdEncoding.EncodeToString([]byte(input)), true
	case "sort", "reverse", "unique":
		if input == "" {
			return "", true
		}
		rows := strings.Split(strings.TrimSuffix(input, "\n"), "\n")
		switch step {
		case "sort":
			sort.Strings(rows)
		case "reverse":
			sort.Sort(sort.Reverse(sort.StringSlice(rows)))
		case "unique":
			out := rows[:0]
			for _, line := range rows {
				if len(out) == 0 || out[len(out)-1] != line {
					out = append(out, line)
				}
			}
			rows = out
		}
		return strings.Join(rows, "\n") + "\n", true
	}
	return "", false
}

// change runs under the session lock. Only a new local grant resets the history.
func (s *Session) change(action string, body []byte) int {
	if (action == "jobs" || action == "status") && len(body) == 0 {
		return 200
	}
	var r request
	if json.Unmarshal(body, &r) != nil {
		return 400
	}
	id, err := uuid.Parse(r.ID)
	if err != nil || id.String() != r.ID {
		return 400
	}
	active, evict, existing := s.find(r.ID)
	if existing != nil {
		if action != "cancel-job" || existing.State != "running" || len(r.Steps) != 0 || r.Input != "" {
			return 409
		}
		existing.State = "cancelled"
		return 200
	}
	if action != "submit-job" || !r.valid() {
		return 400
	}
	if active >= 2 {
		return 503
	}
	if len(s.jobs) == 8 {
		s.jobs = append(s.jobs[:evict], s.jobs[evict+1:]...)
	}
	j := &receipt{ID: r.ID, Steps: r.Steps, State: "running"}
	s.jobs = append([]*receipt{j}, s.jobs...)
	go s.execute(j, r.Input, s.grant)
	return 200
}

func (s *Session) execute(j *receipt, input string, grant uint64) {
	deadline := time.Now().Add(15 * time.Second)
	for _, step := range j.Steps {
		next, ok := transform(step, input)
		s.mu.Lock()
		if grant != s.grant || j.State != "running" || !s.allowed() {
			s.mu.Unlock()
			return
		}
		if !ok || len(next) > 4096 || time.Now().After(deadline) {
			j.State = "failed"
			s.mu.Unlock()
			return
		}
		j.Completed++
		if j.Completed == len(j.Steps) {
			j.Output = base64.StdEncoding.EncodeToString([]byte(next))
			j.State = "completed"
		}
		s.mu.Unlock()
		input = next
	}
}

func (r request) valid() bool {
	if len(r.Input) > 4096 || len(r.Steps) < 1 || len(r.Steps) > 16 {
		return false
	}
	for _, step := range r.Steps {
		if _, ok := transform(step, ""); !ok {
			return false
		}
	}
	return true
}

func (s *Session) find(id string) (int, int, *receipt) {
	active, evict := 0, -1
	for i, j := range s.jobs {
		if j.ID == id {
			return active, evict, j
		}
		if j.State == "running" {
			active++
		} else {
			evict = i
		}
	}
	return active, evict, nil
}
