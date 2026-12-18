# U21: the front door of an update with no downtime (ROL-064)

Date: 2026-12-17. Machine: framework, Linux x86-64. Build: `cargo build -p anima-hub` (debug) of
`updates/u21-front-door` at `56c2d7f7e`.
Status: research evidence for ROL-064, not a built function.
Owner: [daemon and hub update plan](../../plans/daemon-and-hub-update-plan.md), task U21, ruling R-895.

## The question

ROL-064: the new hub starts beside the previous hub on the same state. After its check (ROL-035)
each new connection goes to the new hub. The previous hub takes no new connection, keeps its live
sessions for at most 24 hours, then stops. The address and the link key do not change. One front
door holds the address and the link. This record says what the hub program of today does when two
hub processes share one state, what the front door can be, and what must change.

## Threat and failure model

- **Two writers on one database.** Each loop that reads due work without a claim runs twice. Each
  start-up step that "cleans up after the previous process" removes the state of a process that
  still runs.
- **Two processes, one bus.** Live updates are published in the process that writes them. A client
  on the other process does not see them.
- **The switch.** A new connection can reach no hub (a gap), the wrong hub (a hub that has not
  passed its check), or a hub that holds no state for it (a session ticket of the other hub).
- **Hostile input.** A front door that is a proxy hides the peer address. The hub then needs a
  header that names the peer (PROXY v2). A header is hostile input: the hub must take it only
  from the front door and parse it with checked lengths. A control channel that starts the switch
  is a trust boundary: only the owner of the hub root may use it.
- **Secrets.** A second hub process reads the same key file; no copy of a key is made. The link key
  stays in the one link process. Tickets (API-009) stay in the memory of the hub that made them;
  they are not shared between processes. Nothing of this spike logged a token, a ticket, a
  password or a database address: the sign-in token was kept in an owner-only scratch file and the
  scripts print `<saved>` in its place (LOG-007).
- **Migrations.** The new hub migrates while the previous hub serves. A migration lock stops the
  answers of the previous hub for the time of the lock.

## Method

All work was on this computer, on loopback, with throwaway state in the scratch area of the
session: a PostgreSQL 17.12 server (`initdb`, trust login over a Unix socket, the roles of
`deploy/postgres/roles.sql`), one key file of 32 random bytes, one data-key folder and one files
folder. Each hub process got the same `ANIMA_DATABASE_URL_FILE`, `ANIMA_KEY_FILE`,
`ANIMA_DATA_KEY_DIR` and `ANIMA_FILES_DIR`, and its own `ANIMA_LISTEN` port.

```sh
anima-hub migrate                                   # as anima_owner, once
anima-hub operator set spike < op.pw                # password from a 0600 file
ANIMA_LISTEN=127.0.0.1:18441 ANIMA_PERMITTED_NETWORKS=127.0.0.0/8 ... anima-hub   # hub A
ANIMA_LISTEN=127.0.0.1:18442 ANIMA_PERMITTED_NETWORKS=127.0.0.0/8 ... anima-hub   # hub B
ANIMA_LISTEN=127.0.0.1:18451 ANIMA_LINK_SOCKET=<root>/link/hub.sock ... anima-hub   # link mode
```

The scripts stayed in the scratch area (they are not reusable tests):

- a layer-4 front door in Bun (`node:net`): each new TCP connection goes to the port named in a
  file; an open connection keeps its hub;
- a probe that makes a new connection for each `GET /health`, every 2 ms;
- a `graphql-transport-ws` client that holds a `heartbeatAdded` subscription and counts messages;
- a probe of the link socket in Python: a PROXY v2 header with a link device address, then
  `GET /health`, with a new connection each 2 ms and one kept connection;
- a listener hand-over prototype in Python: a parent binds once and passes the listening socket to
  child A, then to child B (`pass_fds`), then tells A to stop accepting.

The test device was `127.0.0.1` (the address policy refuses it, so its heartbeats say "the address
is not permitted") and `192.0.2.1` (TEST-NET-1, a TCP check with a 3 s timeout that never answers).

## Measured

| # | Experiment | Result |
| --- | --- | --- |
| M1 | Start hub B while hub A serves, on the same database, key and folders | B answered `/health` 63 ms after its start (debug build, migrated database). Both served. |
| M2 | A session row that hub A holds live, then hub B starts | B logged `stale sessions ended, ended: 1`. The row got `end_reason = hub_shutdown` and an audit entry `end`, while A still ran. |
| M3 | A fast check (20 s interval, the probe fails at once), A alone, then A and B | Alone: 3 heartbeats a minute. Both: 3 a minute, written by A and B in turn (the `next_due_at` of the row orders them). No double write in 3 minutes. |
| M4 | A slow check (3 s timeout, 20 s interval, no retries) with A and B | Two heartbeats for each interval, 0.1 s to 0.9 s apart: `20:24:32.786` and `.875`, `52.893` and `53.786`, `25:13.893` and `14.786`, `34.787` and `34.893`. Each hub probed the device. |
| M5 | A subscription on A and one on B, during M3 | In one minute the subscriber on A got 1 heartbeat and the subscriber on B got 2: each got only the heartbeats that its own hub wrote. The database had 3. |
| M6 | Switch of the layer-4 front door from A to B under the probe (20 s, one request each 2 ms) | 1742 answers, 0 failures, slowest answer 64 ms. 666 connections went to A, 1077 to B. The subscription on A that was open before the switch stayed open and kept its messages. |
| M7 | `SIGTERM` to hub A with the subscription open | A ended 22 ms after the signal. The subscription closed with WebSocket code 1006 (no close frame). |
| M8 | A second link-mode hub with the same `ANIMA_LINK_SOCKET` | At its bind it removed the socket file of the first hub and made its own (new inode). Two listeners stayed, and only the new one can be reached by its path, before the new hub passed any check. |
| M9 | Two link-mode hubs on two socket paths; `mv hub-b.sock hub.sock` under the probe; then the old hub stopped with `SIGSTOP` for 2 s | 4531 new connections, 0 failures, slowest 2 ms, also while the old hub was stopped: each new connection after the rename reached the new hub. The kept connection lost about 2 s of requests while the old hub was stopped: it stayed on the old hub. |
| M10 | Listener hand-over prototype (no hub code) | 5578 requests, 0 failures, slowest 4 ms. A answered 2235, B 3343. |
| M11 | A second hub on a port in use | `anima-hub: cannot listen on 127.0.0.1:18442 (address in use)`. The hub does not share a port (no `SO_REUSEPORT`). |
| M12 | A transaction as `anima_owner` that adds a column to `checks.checks` and holds the lock for 3 s, while hub B answers `check(id:)` each 20 ms | No error. One answer took 2994 ms: the reads of the table waited for the whole lock. |
| M13 | A row of a newer release in `_sqlx_migrations`, then `anima-hub migrate` | `rollback history upgrade held`, exit 1. `anima-hub` (serve) on the same database started (`hub started`): the start checks only `require_schema`. |

## What the code shows

### Two hubs on one database and one root

- **The root lock.** `anima-local-hub run` takes the lock file `lock` of the root, and `anima-database`
  refuses a second server on one cluster (exit code 10). So a second `run` on the same root is
  refused. The second hub must be a second member of the one group, not a second group.
- **Locks in the database.** Work that claims rows is safe with two hubs: the notification outbox
  (`claim_due`), the jobs and builds queues (`FOR UPDATE SKIP LOCKED`), the reminder sweep and the
  audit chain (`pg_advisory_xact_lock`), and the per-device credential lock. Loops that read due
  work with no claim run twice: the check scheduler (`checks::store::due`, M4), and by reading,
  each loop of `upkeep::spawn` that is a timer in the process (retention, `access_prune`,
  `audit_chain` daily check, publishing, the job and build lease sweeps, the metrics collector, the
  stale watch, the source accounts, the bot schedule, the certificate routes, the runner, the VPN
  reader, the library, the remote receipts, and, on a hosted hub, `hub_device` and
  `link_presence`). Only the checks were measured.
- **Start-up steps that change shared state.** `sessions::open` ends each live session row (M2).
  `permit_networks` replaces the stored permitted networks with the list of the hub that starts.
  `link_audit_entries` links audit entries (safe: it takes the chain lock).
- **The socket folder.** The link socket and the socket of the hub's own daemon are made by
  `private_socket`, which removes a socket that is at the path (M8). The hub never removes its
  socket at its end. The link control socket and the dial socket belong to `anima-link`; both hubs
  can use them.
- **The link key.** It is in the state of `anima-link`, one process, which dials the target socket
  again for each stream (`hublink.forward`, `target.dial`). The hub does not hold the key. A change
  of the process at the end of the target path changes the hub for each new stream (M9), and the
  key does not move.
- **Sealed files and keys.** Both hubs read the same key file and the same data keys at the start.
  The file store serializes writers with an advisory lock in the database. Nothing was found that
  breaks with two readers.
- **Memory of one process.** The live-update bus (`events::Bus`), the session tickets and tunnels
  (`sessions::Live`), the sign-in copies, the session reads, the reminder subscribers (the hub
  "queues no reminder to a channel" while one `reminderFirings` subscription is open), the metrics
  and VPN feeds and the build updates are in the memory of one process. A second process does not
  see them (M5).

### The front door

- **The hub's own routing** cannot be the front door: it routes in one process.
- **`route-proxy`** is the proxy of the public names of applications, with its routes from the hub's
  socket. It is not in front of the hub's own address.
- **The link** is already the front door of each device and client that comes through the link: it
  holds the address and the key and dials the target per stream. An atomic rename of the new hub's
  socket onto the target path switches it with no gap and no change to the Go program (M9). The hub
  must then make its socket at a path of its own and must not replace a socket it did not make.
- **The TCP address** (the hub on a server with TLS on its VPN address, `deploy/compose.yaml`
  `ANIMA_HUB_ADDRESS:443:8443`; the hosted hub behind the pool; the one-click loopback port) needs
  one holder. Two ways were measured:
  - a layer-4 proxy (M6): no gap, but the hub sees the address of the proxy. The hub refuses
    `172.16.0.0/12` as a client network ("container and proxy addresses, never clients"), so a proxy
    container is refused by NET-002 unless it sends a PROXY v2 header and the hub takes the header
    only from it. The hub already parses PROXY v2 on the link socket.
  - a listener hand-over (M10): the supervisor binds once and gives the listening socket to the hub
    that serves. No gap, the peer address stays true, TLS and its certificate stay in the hub
    (SEC-007, WEB-008 are unchanged), and no new program and no new parser are needed. The hub
    must take a listening socket from its parent in place of binding (`listen::listen` binds today).
- **`anima-local-hub`** already starts the database, the migration, the gateway, the hub and the
  link in one group for one root, and runs in the pool's container. It is the natural front door:
  it holds the sockets, starts the second hub, runs the check, makes the switch and stops the
  previous hub.

### The drain

- **Today** a stop is the end: `serve_until` ends each session of `Live` with `HUB_SHUTDOWN`, stops
  accepting, drains requests for 10 s (`DRAIN_LIMIT`), and aborts the rest. M7 measured 22 ms with no
  open request. There is no mode "take no new connection, keep the sessions".
- **Plain HTTP and kept-alive connections** must close at the switch, after their request, so that
  the next request comes through the front door to the new hub.
- **GraphQL subscriptions** must not stay on the previous hub: it would show only what it writes
  itself (M5). The previous hub must close them at the switch with a close code that tells the
  client to connect again (WebSocket 1012, "service restart"), so that the client subscribes on the
  new hub. Today the close is 1006.
- **The session tunnel** (remote desktop and VNC through `guacd`, the SSH terminal, files) is the
  class that stays on the previous hub for at most 24 hours. Each tunnel is one upgraded connection
  with its state in `Live`. Three facts block this today: the new hub ends their rows at its start
  (M2); an operator's `endSession` on the new hub finds no tunnel in its own `Live`; and a session
  change that the previous hub writes is published on its own bus only, so the clients, now on the
  new hub, do not see the end of a session.
- **Tickets** (API-009: single use, 30 s) are in the memory of the hub that made them. A ticket that
  the previous hub gave just before the switch cannot be redeemed through the front door after the
  switch. The window is one request time. The ticket must stay in one process; the client starts the
  session again once when the tunnel refuses a ticket during a hand-over.
- **Daemon pushes** are short requests, one connection each, so they go to the new hub at the next
  push. The ROL-035 check needs one push to the new hub before the switch: it must come through a
  private check address of the new hub, not through the front door.
- **The gateway** (`anima-gateway`) is reached by the hub at `ANIMA_GUACD`. The previous hub keeps
  its gateway for its tunnels; the new hub can use a new gateway at its own port.

### A second version on the same database

- ROL-034 and ROL-037 apply to each hour of the 24 hours: the previous hub runs on the migrated
  database. U9 is still the gate.
- The migration of the new hub runs while the previous hub serves. A lock in a migration stops the
  answers of the previous hub for the time of the lock (M12: 2994 ms for a 3 s lock). A migration of
  a release for this update must take only short locks. `migrate` sets `lock_timeout = '5s'`, so a
  migration that waits more than 5 s for a lock fails and the new hub does not start: the previous
  hub keeps serving.
- The older hub cannot start again after the newer hub migrated (M13): `anima-local-hub` runs
  `migrate` before each start of the hub, and `migrate` refuses a ledger row that it does not know.
  "Send new connections to it again" works only while the previous hub still runs. The second way
  back of R-189 ("the older image on the same volume") needs a change of `migrate` (part of U9).
- `migrate --review-history` needs a database with no other session (`isolated`), so a release that
  needs it cannot use this update. That is ROL-036: the update with a stop.
- A leader rule is needed for the background work: one hub at a time runs the loops of
  `upkeep::spawn` and the check scheduler. A PostgreSQL session advisory lock on a connection of its
  own is the smallest rule: the holder runs the loops; when its process ends, PostgreSQL frees the
  lock. At the switch the previous hub stops its loops and frees the lock, and the new hub takes it.

## What the hub program must change

The plan takes these as proposed requirements ROL-065 to ROL-070 (not approved) and tasks U22 to U27.
Where the front door of a hub on a server is, is the open decision OD-W-NEW-frontdoor of the plan.

1. One hub runs the background work: a leader lock in the database (ROL-065, U22).
2. A session row names the hub process that holds it; a start ends only the rows of a process that is
   gone; an end of a session reaches the process that holds it; a session change of the previous hub
   reaches the subscribers of the new hub (ROL-066, U23). After the switch the previous hub runs no loop
   and takes no request, so it writes only session changes.
3. A hand-over mode of the hub: take no new connection, close requests, kept-alive connections and
   subscriptions (1012), give no new ticket, keep the tunnels up to 24 hours, free the leader lock,
   then end (ROL-067, U24).
4. The hub takes its listening sockets from its parent and has a private check address; it does not
   replace a socket that it did not make (ROL-068, U25).
5. `anima-local-hub` is the front door: it holds the address and the link socket path, starts the
   new hub beside the previous one, runs the ROL-035 check at the private address, switches, can
   switch back while the previous hub runs, and stops it (ROL-068, U26).
6. Migrations of a release for this update take only short locks (ROL-069, part of U9).
7. An older hub can start on a database that a newer hub migrated when ROL-034 holds (ROL-070, part of U9).
8. The client connects again after a close 1012 and starts a session again once after a refused
   ticket during a hand-over (ROL-067, U27).

## Not measured

- A real session tunnel through `guacd` (VNC, RDP or SSH) across the switch: the spike had no device
  and no gateway. The claims about tickets and tunnels come from the code.
- A daemon push through the link, and the ROL-035 check of a new hub.
- Two different versions: both hubs were the same build. M12 and M13 stand in for a migration.
- The 24-hour hold, the memory of two hub processes in one pool container, and a release build.
- The metrics collector and the other loops of `upkeep::spawn` with two hubs: only the checks ran.
- `anima-local-hub` itself: the spike started `anima-hub` directly. The rename and the hand-over were
  done by hand and by a prototype, not by the supervisor.
- macOS and Windows: the rename of a Unix socket and the hand-over of a listening socket were measured
  on Linux only.
