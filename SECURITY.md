# Security

## Report a vulnerability

Do not open a public issue for a vulnerability. Report it privately on GitHub: open
<https://github.com/TheArctesian/anima.ing/security/advisories/new> ("Report a vulnerability" on the Security tab).
Give the versions of the hub and of the application, the operating system, the steps, and what an attacker gets.

## Which versions get fixes

The stable release (the branch `main`) and the nightly (the branch `staging`). An older release gets no fix: update
it.

## What each part trusts

- The hub listens only on loopback or on a private network (RFC 1918, `100.64.0.0/10`, `fc00::/7`), never on a
  public address and never on all addresses. On each address that is not loopback it needs TLS (SEC-001, NET-003).
- Each operator signs in to the hub, and the hub decides each access. A device never trusts a viewer by itself.
- A remote desktop server (VNC or RDP) on a device still asks for its own sign-in. Anima checks the certificate or
  the host key of each device, and asks the operator before it accepts a new one.
- The device link (`anima-link`) runs as the person who signed in on the computer. Its control socket is open only
  to that user. Its local port listens only on loopback, and on Linux and Windows it closes a connection that comes
  from a different user of the computer.
- The daemon on a device opens no TCP port for its token, and keeps the token in files that only its user can read
  (HMD-054).
- The daemon installs only a release whose record is signed with the keys that are built into it, and checks the
  size and the SHA-256 of the file (ROL-010). The desktop application installs only updates that its updater key
  signed.

## What is safe to share in public

- "Copy details" of a session. It holds no address, key, token or content of the session.
- Never post logs, memory dumps, tokens, keys, invites or pictures of a session in a public place.
- Never run a "fix script" that somebody posts in a comment. Take commands only from the documents and the releases
  of this repository.
