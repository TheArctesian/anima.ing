package workspaceauth

import (
	"bytes"
	"encoding/base64"
	"testing"
	"time"
)

func TestLoginReuseStaysOptIn(t *testing.T) {
	now := time.Now().UTC()
	for _, reuse := range []bool{false, true} {
		login := Login{
			Session:    "01000000-0000-4000-8000-000000000001",
			Principal:  "01000000-0000-4000-8000-000000000002",
			Workspace:  "01000000-0000-4000-8000-000000000003",
			Generation: 1, Provider: "codex", Reuse: reuse,
			ValidUntil: now.Add(12 * time.Second), ExpiresAt: now.Add(time.Minute),
		}
		encoded, err := Encode(login)
		if err != nil {
			t.Fatal(err)
		}
		frame, err := base64.RawURLEncoding.DecodeString(encoded)
		if err != nil || bytes.Contains(frame, []byte(`"reuse"`)) != reuse {
			t.Fatal("manual requests must retain their original wire format")
		}
		received, err := Decode(encoded)
		if err != nil || received != login {
			t.Fatal("provider login changed in transit")
		}
	}
}

func TestWorkspaceSharingRequiresADistinctMode(t *testing.T) {
	now := time.Now().UTC()
	request := Login{
		Session:    "01000000-0000-4000-8000-000000000011",
		Principal:  "01000000-0000-4000-8000-000000000012",
		Workspace:  "01000000-0000-4000-8000-000000000013",
		Generation: 2, Provider: "claude", Shared: true,
		ValidUntil: now.Add(12 * time.Second), ExpiresAt: now.Add(time.Minute),
	}
	encoded, err := Encode(request)
	if err != nil {
		t.Fatal(err)
	}
	result, err := Decode(encoded)
	if err != nil || result != request {
		t.Fatal("lost shared sign-in mode")
	}
	request.Reuse = true
	if _, err := Encode(request); err == nil {
		t.Fatal("ambiguous sign-in mode was allowed")
	}
}
