# Bundled WayVNC check

Date: 2026-12-02. Owner: LVS-W3 of
[the Linux screen-sharing plan](../plans/linux-screen-sharing-plan.md).
Status: Partial automated evidence. Installed GUI compatibility remains Open in
HT-NEW-wayvncbundle. This report adds no requirement.

The Ubuntu 22.04 runtime uses WayVNC 0.10.2, neatvnc 1.0.4 and aml 1.0.0, pinned by
source hashes in `apps/desktop/src-tauri/wayvnc-tree/sources.json`. Its private library
closure and glibc 2.35 ceiling passed the packaging checks. The upstream tests passed:
three neatvnc suites, including its authentication handshake suite, and two WayVNC
suites. The runtime starts in a fresh Ubuntu 22.04 container without system WayVNC.

A separate, temporary host ran against the existing Hyprland 0.56.2 session on framework,
on loopback port 15907. The tested WayVNC executable SHA-256 was
`61aa560e584dbe67cf88c622512d792eee6f0864dd0e2b4133cb00351b82b74d`. It used a generated password and configuration passed through
stdin. The test did not change the real hub credential, the application's sharing
choice, a system package, or the desktop configuration. It sent no keyboard or
pointer input and stored no pixels or clipboard content.

Observed results:

- The runtime attached to the current compositor and advertised a nonempty existing
  display in the RFB ServerInit response.
- Security types were 129, 5, 30 and 2. Anonymous type 1 was not offered.
- A wrong VNC password was refused. The generated password completed type 2 authentication.
- A second connection with the same generated password succeeded.
- Terminating the test host closed the private listener.

A read-only registry probe also found capture, virtual keyboard, virtual pointer,
clipboard control and output interfaces. Interface advertisement does not prove
that each operation works.

Not verified by these checks: the installed application's enable/disable flow and
credential publication, Guacamole rendering, actual keyboard and pointer input,
clipboard transfer and stress, output switching/removal, or upgrade/restart behavior.
Those checks remain in HT-NEW-wayvncbundle; no statement of supported Hyprland remote
interaction follows from this partial proof.
