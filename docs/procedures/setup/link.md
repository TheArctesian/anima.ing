# Link setup guide (`anima-link`)

This guide runs the link by hand: an encrypted connection from a device to a hub, with no VPN
client, no account and no administrator rights. Plan: `docs/plans/one-click/one-click-plan.md`, Section 4.1
(LNK-001 to LNK-008, and the proposed LNK-009). Source: `link/`.

**Status.** `anima-link` is a program that runs by itself. The hub has a link mode for it
(plan item S5, Section 7): the hub then names each device in its rules. Nothing starts the two
programs together yet (plan items S4 and S6); this guide starts them by hand. A service other
than the hub learns nothing about the device from the link, and every connection reaches it from
`127.0.0.1`: put only a service with its own sign-in there.

Rules for this guide:

- Each code block starts with a comment that says where it runs.
- Words in `<ANGLE_BRACKETS>` are values you fill in.
- An invite and a hub address are secrets. Never paste one into chat, a note, a ticket or a
  commit. `anima-link` reads an invite from standard input and never takes one as an argument,
  because other users of a computer can read the arguments of a process.

## 1. Build

```sh
# On each computer, or once on a Mac: the script builds for macOS and Linux.
link/build.sh          # writes link/bin/anima-link-<os>-<arch>, 15 to 17 MB each
```

Go 1.27 is necessary to build. Nothing is necessary to run.

## 2. Start the hub link

```sh
# On the hub computer.
anima-link hub -state <HUB_STATE_DIR> -target 127.0.0.1:<PORT>
```

- `-target` is the path of the hub's socket (Section 7), or the loopback address of another
  service. The link refuses any other address.
- `<HUB_STATE_DIR>` holds the hub's key, its list of devices and its open invites. Only your user
  can read it; `anima-link` refuses a directory that others can reach. Keep its path short (a
  socket is made in it).
- The first start chooses a relay and saves it. The hub's address contains its key and its relay,
  so it stays the same at each later start (LNK-001).
- The hub link needs the network at its start: it sends a message to itself through the relay.
  If the relay does not carry it, the start fails with "the relay does not carry this hub's
  messages". The relay is then not reachable, or it refuses this hub's key.

Relays. With no `-relay`, the hub uses the nearest of the shared relays in the default relay map of
Tailcat (`https://tailcat.dev/derpmap.json`). A relay cannot read traffic, but whoever runs it can
record which keys and addresses connect, and these relays have a rate limit. A relayed path is slow for remote display (about 4 to 9 Mbit/s when the relay
adds 40 ms; spike report `docs/plans/one-click/spike-link.md`, on its branch). To use a relay
of your own, start with `-relay <HOST>[:<PORT>]` (9). A hub that already has a relay moves to the
one that you give (6.1). The Headscale relay of the VPN setup does not work as it is: it accepts
only the keys of its own network.

The UDP port. A device reaches the hub directly when one of the two has an open way in. The hub link takes a random UDP port
at each start, so a router cannot open it. A device behind a strict NAT, such as a commercial VPN, then stays relayed. To
give each device a direct path, choose one port, for example 41641, and do these steps (DRS-002):

1. Start the hub link with `-udp-port 41641`. With `anima-local-hub`, use `run --link-udp-port 41641`.
2. On the router of the hub, forward UDP port 41641 to the hub computer, to the same port. On a hub with a public
   address, open UDP port 41641 in its firewall.
3. Run `anima link devices`. The device shows "direct".

Only a permitted key gets an answer on this port (LNK-002). When a different program has the port, the hub link uses a random
one and writes a warning in its log. Do not open the port by UPnP: the link has no port mapper.

A relay that admits only known keys (HMD-093 to HMD-096) needs a relay controller. Give the hub link both
`-relay-keys <ADDRESS>` and `-relay-keys-token-file <FILE>`, or neither: `<ADDRESS>` is the `https://` address of
the controller, and `<FILE>` holds this hub's token, which is a secret. The hub then sends the public keys of the
hub, of its devices and of its open invites before each of them connects
([hosted-relay-keys.md](../../../contracts/hosted-relay-keys.md)). When the controller does not take a new key, the
hub gives no invite, permits no new device and renews no key. The controller is a part of the pool service. How a
self-hosted hub gets a token is not decided (HM-D38 of [hosted-mode.md](../../proposals/hosted-mode.md)).

## 3. Add a device

```sh
# On the hub computer. The answer holds the invite: a secret, valid for 15 minutes, for one use.
anima-link ctl -state <HUB_STATE_DIR> invites.make '{"name":"<DEVICE_NAME>"}'
```

Give the invite to the person at the device by a private channel.

```sh
# On the device. Type or paste the invite, then press Return.
anima-link join -state <DEVICE_STATE_DIR>
```

`join` prints the fingerprint of the device's key. Compare it with the hub's list:

```sh
# On the hub computer.
anima-link ctl -state <HUB_STATE_DIR> devices.list
```

If the fingerprint in the list is a different one, another party used the invite: revoke that
device (5) and make a new invite. A wrong, used or expired invite gets no answer; `join` then says
that the hub did not answer. A hub that is off gives the same message.

## 4. Use the link

```sh
# On the device.
anima-link device -state <DEVICE_STATE_DIR> -listen 127.0.0.1:<LOCAL_PORT>
```

`127.0.0.1:<LOCAL_PORT>` on the device now reaches the service on the hub computer.

```sh
# On the device: the path is "direct" or "relayed" (LNK-006).
anima-link ctl -state <DEVICE_STATE_DIR> status
```

`status` also gives `localFailures`: for each local port, the last connection that failed since the device link
started, with a fixed reason (`refused`, `timeout`, `not_permitted`, `unreachable` or `other`) and its time. It holds
no address.

`devices.list` on the hub shows the path of each device, and the name of the relay region when it is relayed (from
the relay map of the hub; the region code when the map gives no name, TRL-002). It shows `sent` and `received`, the
bytes to and from the device since the hub link started, and `handshake`, the last handshake of the tunnel
(LNK-019). It also shows `seen`: the time of the last sign of the device (HMD-047). The device link keeps one stream
open to port 446 of the hub link (the reverse port) and writes the line `here` on it each 15 seconds. A device
that gave no sign since the hub link started has no `seen`. A device link that is older than the reverse port
gives no sign, and a hub link that is older refuses the stream: the device link then tries again each minute
and its local port is not affected.

A hub reaches a local TCP port of a device through the link only when the person on the device turned the
port on (HMD-048, HMD-049). The list of open ports is empty at first. It can hold port 22 (SSH), port 5900
(VNC) and port 3389 (RDP) on Windows and Linux. Apple Silicon macOS can also use port 3389 with Anima's bundled host (MRDP-004). Turn it on in Anima's Remote access settings on the Mac. Allow the requested macOS permissions, copy the dedicated RDP password and check the certificate in the device's RDP settings. The Anima menu bar has a Stop Remote Desktop action. VNC remains a separate connection.

```sh
# On the device: show the list, turn a port on, turn it off. The device link needs no restart.
anima-link ports -state <DEVICE_STATE_DIR>
anima-link ports -state <DEVICE_STATE_DIR> on 22
anima-link ports -state <DEVICE_STATE_DIR> off 22
```

The hub link asks the device for the port on the stream of the reverse port, and the device gives the
connection on a new stream to port 447 of the hub link. The hub gets it from the socket `dial.sock`, which the
hub link makes beside `control.sock`. A hub that has `ANIMA_LINK_CONTROL` uses that socket for each TCP
connection to a link address. The link carries TCP only: a check that needs ICMP or UDP is Unknown for such a
device.

What the device link does by itself:

- It pings the hub each 15 seconds. This keeps the link ready, and it connects again after a hub
  restart (about 15 to 30 seconds). After the computer sleeps, it pings the hub at once (LNK-017).
- When a remote display session starts (port 5900, port 3389 or the bundled RDP host), it wakes the display and keeps
  the computer and the display awake until the last display session ends (TRL-003). `-no-display-wake` turns this
  off.
- When the hub asks, it sends a Wake-on-LAN packet to the local network for a different computer (TRL-004).
  `-no-wake-on-lan` refuses each such request.
- It renews its key in the last 30 days of the key's 180 days (LNK-005). The sessions that are
  open at that moment end once. A device that was off for the whole 30 days needs a new invite.

## 5. Remove a device

```sh
# On the hub computer. <KEY> is the "key" of the device in devices.list.
anima-link ctl -state <HUB_STATE_DIR> devices.revoke '{"key":"<KEY>"}'
```

The device's open sessions end in less than a second, and its key cannot connect again (LNK-004).

## 6. Change the relay

A different relay is a different hub address. Two steps let the connected devices follow:

```sh
# On the hub computer. Step 1: tell the connected devices the address that the hub will have.
anima-link ctl -state <HUB_STATE_DIR> relay.announce '{"relay":"<HOST>[:<PORT>]"}'
# Wait until each device has been connected once (a device reads the notice each 5 minutes).
# Step 2: change. The hub link stops and does not start by itself: start it again as in 2.
anima-link ctl -state <HUB_STATE_DIR> relay.switch
```

For a relay of more than one node, give `relay` the list of nodes (9.5).

After step 2 the hub has a new address. If you use a domain name, put the new address
(`address.show`) in the TXT record.

If the hub link cannot start on the new relay after step 2 (for example the name was wrong), no
verb can run. Start it once with `-relay <HOST>[:<PORT>] -replace-relay` to take a relay that works. The
devices that learned the announced address cannot follow this change.

A device that gets no answer at the old address tries the announced address after about 45
seconds. It moves only when the hub itself answers there through the tunnel. A device that was off during step 1 does not know the new address. It needs a new
invite, or a domain name:

- Optional, off by default: put the hub address (`anima-link ctl ... address.show`) in a TXT
  record named `_anima-link.<NAME>`, and join each device with `-hub-name <NAME>`. A device then
  finds a hub that moved.
- **Warning.** DNS is public. An address in DNS shows the hub's key, its pre-shared key and its
  relay to everybody. The list of permitted devices is then the only protection. The hub still
  refuses each key that is not in its list.
- A device moves only to an address that has the key and the pre-shared key of the hub that it
  joined. So a false record in DNS cannot send a device to another hub; it can only fail to help.

### 6.1 Give the hub link a different relay

When you start a hub that has a relay with a different one in `-relay` (or in `--link-relay` of
`anima-local-hub run`), the hub moves to it by itself (HMD-079 to HMD-081):

1. The link starts on the relay that it has and tells the connected devices the address that the
   hub will have.
2. It switches when each device that connected in the last 30 days has read that address, or after
   7 days, whichever comes first. The hub also waits for a device of which it has no record of a
   connection. A hub with no device switches about 30 seconds after its start.
3. At the switch the link starts again by itself. Open sessions end. A device that read the
   address reaches the hub again after about 45 seconds.
4. Until a device connects on the new relay, the hub keeps the relay of before. If the link does
   not start on the new relay 3 times in 10 minutes, the hub goes back to it. It then does not try
   the refused relay again for 7 days.

A start with no `-relay` does not stop a move that waits. A start that gives the relay that the
hub has cancels it. A device that was off during the whole move needs a new invite or a domain
name, as above.

```sh
# On the hub computer.
anima-link ctl -state <HUB_STATE_DIR> relay.show
```

Expected output while a move waits:

```json
{"relay":"<OLD_NAME>","nodes":["<OLD_NODE>"],"kind":"<OLD_KIND>","next":"<NEW_NAME>","nextNodes":["<NEW_NODE>"],"nextKind":"own","since":"<TIME>","events":[{"at":"<TIME>","step":"started","from":"<OLD_NAME>","to":"<NEW_NAME>"}]}
```

`step` is `started`, `ended` (the link started on the new relay), `went_back` or `cancelled`. The
log holds one line for each step, with the two relay names.

`relay.switch` during a move switches at once, and the way back stays. `relay.announce` of a
different relay cancels the move. `-replace-relay` takes the given relay at once, with no move and
no way back: the devices cannot follow.

## 7. The hub behind the link

The hub has a link mode (plan item S5). In it the hub's rules name a device, not a network
address.

```sh
# On the hub computer. The folder must be the hub user's, with mode 0700.
ANIMA_LINK_SOCKET=<FOLDER>/link.sock ANIMA_LISTEN=127.0.0.1:<PORT> anima-hub
anima-link hub -state <HUB_STATE_DIR> -target <FOLDER>/link.sock
```

- The hub and `anima-link` must run as the same user. Either can start first.
- Do not set `ANIMA_PERMITTED_NETWORKS`. The hub permits this computer (loopback) and the
  devices of the link. The hub refuses to start on an address that is not loopback.
- Each device has a link address, for example `fd41:4e49:4d41:5acc:…`. `devices.list` shows it
  as `address`. The hub's audit log, its event log and the list of builders show the same
  address. It is a name, not a network address: no packet goes to it.
- A device keeps its address when it renews its key. A builder that the device enrolled stays
  bound to it (BLD-024).
- A key that left the list (revoked, or replaced by a renewal) is never permitted again. A
  revoked device that joins again must first make a new key: use a new state folder on the
  device. It then gets a new address, and what the hub bound to the old address stays unused.
- **Always give the socket as the target of a hub.** With a loopback target the hub cannot tell
  the devices apart: each device looks like this computer, a builder token works from each
  device, and all devices share one request limit. A loopback target is only for a service
  that needs no device names.
- Each local user of the hub computer can connect to the hub's loopback port. They must still
  sign in.
- `anima-link` connects only to a socket that its own user owns, in a folder that no other
  user can reach or replace. It writes the cause to its log when it refuses.

The metrics daemon of a device uses the link too, over a Unix socket (K8 Section 1, R-172):

```sh
# On the device, as the user that runs the daemon. The folder is the daemon's own folder:
# ~/.config/anima-daemon on Linux, ~/Library/Application Support/anima-daemon on a Mac.
mkdir -p -m 700 "<FOLDER>"
anima-link device -state <DIR> -daemon-socket "<FOLDER>/link.sock"
anima-daemon enrol - --hub "unix:<FOLDER>/link.sock"
```

- The link makes the socket with mode 0600. It does not start when other users can reach the
  folder of the socket. The daemon makes the same check before it sends its token.
- The daemon sends nothing to the local port of the link. `--hub http://127.0.0.1:<PORT>` is
  refused.
- A daemon that was enrolled at a port of the link before this change needs no new enrolment.
  After its update it uses the socket `link.sock` in its own folder: start `anima-link device`
  with `-daemon-socket "<FOLDER>/link.sock"`. Until the link has that socket, the daemon keeps
  its samples and sends none.
- While `anima-link device` is stopped the daemon cannot push. Only a program of the same user
  can make a socket at that path.
- The desktop application starts its own `anima-link device` with no socket for the daemon. A
  state folder serves one process, so a second link for the daemon needs a state folder and an
  invite of its own. Who starts the link of the daemon on a computer of a person is not decided
  (HM-D16 of [hosted-mode.md](../../proposals/hosted-mode.md)).

The log of the daemon tells why it does not push (a refused token, a failed push and its cause). It holds
no token, no code and no metric value (LOG-007; R-312):

- macOS (the LaunchAgent): `~/Library/Logs/Anima/anima-daemon.log`. At 1 MiB it becomes
  `anima-daemon.log.1` and a new file starts, so at most 2 MiB stay. Read it with
  `tail -f ~/Library/Logs/Anima/anima-daemon.log` or in the application Console.
- Linux, user unit: `journalctl --user -u anima-daemon`. System unit: `journalctl -u anima-daemon`.
- A unit that was installed before this change writes no file. Run `anima-daemon install` again to
  write the unit again (HT-106).

## 8. Limits and known faults

What the operator accepts with this version, the most important first:

1. With a domain name, the list of permitted devices is the only protection of the hub.
2. On macOS, each local user of a device can use that device's local port, and so reach the service. On
   Linux and Windows the link closes a connection to its local port that comes from a different user of
   the computer, also from `sudo` (TRL-037), and `anima-link ctl -state <DIR> status` counts them in
   `otherUserRefusals`.
3. A relay can always stop the link. It cannot read it.
4. A stolen device renews its key like any other, until you revoke it.

Other limits:


- On each system the link runs only while the person is signed in (HMD-058: a LaunchAgent on macOS,
  a user unit of systemd on Linux, a task at sign-in on Windows). After a restart or an update of
  Windows, nobody can reach the computer through the link until somebody signs in. A computer that
  must be reachable then needs automatic sign-in, or the VPN in unattended mode
  ([setup/vpn.md](vpn.md), TRL-011).
- During a session to a device of the link, the hub opens a port on loopback for its gateway. On Linux
  that port carries only a connection of the user of the hub (TRL-038). On Windows and macOS each local
  user of the hub computer can reach the sign-in of the device through it while the session is open.
- The clock of the hub computer decides when keys and invites expire. A clock that is set forward
  expires every device.
- The first connection of a device is sometimes 5 to 10 seconds late (found in the spike; the
  cause is in the library and is not known).
- On a relayed path the remote screen is slower than on a direct path: the queue of the library to
  the relay is 32 packets and cannot be changed. A relay of your own (9) with a larger queue for
  each client helps.
- No more than 128 open connections for each device and 1024 for all devices.
- `anima-link` uses an unreleased version of the Tailcat library. See `link/UPSTREAM.md`.

## 9. Run a relay of your own

A relay of your own carries the relayed traffic of your hub and its devices in place of the shared
relays (HMD-086). The relay is `derper`, a program of Tailscale. It sees which keys and addresses
connect. It cannot read the traffic.

**Who can use it.** `derper` admits each client that connects to it, so a person who knows its name
can send traffic through your server. Do not use the option `-verify-client-url` of `derper`: at
its start the hub link sends a message to itself with a new key that no list holds, and a relay
that checks keys refuses that key, so the start fails. See
[security-findings.md](../../security-findings.md), "The security review of the relay path of a
paid hosted hub".

You need:

- a server with a public IPv4 address that runs only this relay on ports 80, 443 and 3478;
- a DNS name for it (`<RELAY_NAME>`, for example `relay.example.net`);
- these ports open from the internet: TCP 443 (the relay), TCP 80 (the certificate) and UDP 3478
  (STUN, which helps devices to find a direct path).

The STUN port must stay 3478: `-relay` has no way to name another STUN port. With a certificate
from Let's Encrypt the relay port must be 443.

### 9.1 The name and the ports

Add an `A` record of `<RELAY_NAME>` to the public address of the server. Do not put a proxy in
front of it.

```sh
# On any computer.
dig +short <RELAY_NAME>
```

Expected output: the public address of the server, one line.

### 9.2 Install `derper`

```sh
# On the relay server. Go is necessary, as in 1.
go install tailscale.com/cmd/derper@latest
sudo install -m 0755 "$(go env GOPATH)/bin/derper" /usr/local/bin/derper
derper -version
```

Expected output: nothing from the first two commands (`go` can report the modules that it gets),
then a version line.

### 9.3 Start the relay with a certificate

```sh
# On the relay server. derper gets a certificate from Let's Encrypt for <RELAY_NAME> and renews it.
# It accepts the terms of Let's Encrypt for you: read them first.
sudo env TS_DEBUG_DERP_PER_CLIENT_SEND_QUEUE_DEPTH=1024 \
  derper -hostname <RELAY_NAME> -a :443 -http-port 80 -stun-port 3478 \
  -c /var/lib/derper/derper.key -certdir /var/lib/derper/certs
```

`TS_DEBUG_DERP_PER_CLIENT_SEND_QUEUE_DEPTH=1024` gives each client a queue of 1024 packets in
place of 32 (TRL-010). With the queue of 32 the relay dropped packets, and a relayed remote screen
was slow. The spike measured 1.6 to 2 times the speed with 1024 and no drops
([spike-link.md](../../plans/one-click/spike-link.md)). Keep the same variable in the service
manager of the server, for example `Environment=TS_DEBUG_DERP_PER_CLIENT_SEND_QUEUE_DEPTH=1024` in a
systemd unit.

Expected output, with the date and time at the start of each line (the first of the three can come
later than the others):

```text
STUN server listening on [::]:3478
No mesh key configured
derper: serving on :443 with TLS
```

The program stays in the foreground. For a relay that must stay up, start the same command from the
service manager of the server. `/var/lib/derper/derper.key` is a secret of the relay.

With a certificate of your own, use `-certmode manual` and put `<RELAY_NAME>.crt` and
`<RELAY_NAME>.key` in the folder of `-certdir`. The relay can then use a different port than 443
(`-a :<PORT>`).

Check the relay from another computer. The first request can take some seconds while the relay
gets its certificate:

```sh
# On any computer other than the relay server.
curl -sS -o /dev/null -w '%{http_code}\n' https://<RELAY_NAME>/derp/probe
```

Expected output:

```text
200
```

### 9.4 Give the relay to the hub

For a hub link that you start by hand, at its first start:

```sh
# On the hub computer.
anima-link hub -state <HUB_STATE_DIR> -target <SOCKET> -relay <RELAY_NAME>
```

Expected output: a log line that holds `msg="the hub link is ready" relay=<RELAY_NAME>`. The hub
link sends a message to itself through the relay before it writes that line, so the line shows that
the relay carries the hub. For a relay on a port other than 443, give `<RELAY_NAME>:<PORT>`.

```sh
# On the hub computer, in a second shell.
anima-link ctl -state <HUB_STATE_DIR> relay.show
```

Expected output:

```json
{"relay":"<RELAY_NAME>","nodes":["<RELAY_NAME>"],"kind":"own"}
```

`nodes` holds each node of the relay, with its port when that is not 443. `kind` is `own` for a
relay that the hub was given, and `shared` for a relay of the default map.

For a hub that you start with `anima-local-hub run`, give the relay to `run`
([local-hub.md](local-hub.md), Section 2). Stop an installed hub first.

```sh
# On the hub computer.
anima-local-hub run --link-relay <RELAY_NAME>
```

Expected output: `ready`. The file `log/anima-link.log` below the hub root holds a line with
`msg="the hub link is ready" relay=<RELAY_NAME>`.

`anima-local-hub install` does not write `--link-relay` into the unit file. The link saves the
relay, so a start of the unit with no option keeps it.

A hub that saved a different relay before does not use the new one at once: it moves to it (6.1).

### 9.5 A relay of two nodes

A relay can have two or more nodes (HMD-077). When one node does not answer, a device and the hub
use the next one, with no change of the hub address. Each node is a server with its own DNS name
and certificate (`<RELAY_A>`, `<RELAY_B>`): do 9.1 to 9.3 for each one.

The nodes must be meshed: the hub and a device can be connected to different nodes, and a node that
is not meshed does not pass their messages on. The mesh needs TCP 443 from each node to the other,
and one key that both hold. The key is a secret: a server that has it can join the mesh and see
which keys connect.

```sh
# On the first relay server. Then copy the file to the same path of the second one by a private channel.
openssl rand -hex 32 | sudo tee /var/lib/derper/mesh.key >/dev/null
sudo chmod 600 /var/lib/derper/mesh.key
```

Expected output: none. Then start `derper` on each node with the two options of the mesh:

```sh
# On each relay server, with its own name in -hostname.
sudo env TS_DEBUG_DERP_PER_CLIENT_SEND_QUEUE_DEPTH=1024 \
  derper -hostname <RELAY_A> -a :443 -http-port 80 -stun-port 3478 \
  -c /var/lib/derper/derper.key -certdir /var/lib/derper/certs \
  -mesh-psk-file /var/lib/derper/mesh.key -mesh-with <RELAY_A>,<RELAY_B>
```

Expected output holds these lines (here from the first node):

```text
Got mesh key from static file
DERP mesh key configured
mesh("<RELAY_A>"): will dial "<RELAY_A>" for "<RELAY_A>"
mesh("<RELAY_B>"): will dial "<RELAY_B>" for "<RELAY_B>"
```

A node also lists itself and then ignores itself. When both nodes run, no new line that holds
`mesh connect:` appears. Such lines repeat while a node cannot reach the other.

Give the hub both names, with a comma and no space, in `-relay` or `--link-relay`:

```sh
# On the hub computer, at the first start of the hub link.
anima-link hub -state <HUB_STATE_DIR> -target <SOCKET> -relay <RELAY_A>,<RELAY_B>
```

Expected output: a log line that holds `msg="the hub link is ready" relay=<RELAY_A>`. The relay has
the name of its first node.

The hub address holds the names in this order, and a device tries them in this order. The same
names in a different order are a different relay (6). A device moves to the next node only when it
cannot open a connection to a node: a node that accepts the connection and then does not work is
not passed over. Monitor each node from outside.

