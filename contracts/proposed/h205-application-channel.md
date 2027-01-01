# The application channel (H205)

| Item | Value |
| --- | --- |
| Document | The exact text that task H205 of [hosted-applications-plan.md](../../docs/plans/hosted-applications-plan.md) proposes for K10 ([work-route.md](../work-route.md)), for the requests of the link (HMD-048, HM-T12) and for K3 ([hub-domains.md](../hub-domains.md)). The text of K1 is in [h205-k1.graphql](h205-k1.graphql). K2 does not change. |
| Version | 3 (draft): the corrections of the two reads of the review [h205-contract-review.md](../../docs/research/hosting/h205-contract-review.md) |
| Date | 2027-01-01 |
| Status | Proposed. It is not contract until the operator accepts it (CON-001). No code is built from it. Tasks H206 to H208 move each part to its contract in the commit that builds it, and the last of them deletes this file. |
| Decided | R-NEW-appidentity: OD-HOST-87 A with the forwarder (part b, variant i). |
| Not decided | Each part with the mark **(proposed: OD-HOST-88)**, **(proposed: OD-HOST-148)** or **(proposed: OD-HOST-149)** follows the recommended answer of that row of the plan. |
| Reasons and differences | [h205-contract-text.md](../../docs/research/hosting/h205-contract-text.md) |

## Part 1. K10, changes of sentences that exist

**Section 6.4.1.** After "The applications program makes no connection to a network and never talks to the hub." add:

> One process of it has an exception: the forwarder of Section 6.4.16 connects to one loopback port in the network
> namespace of the container of one application. It is a separate process with no right of the administrator.

**Section 6.4.2, the table.** After the row "Public ports" add:

> | Application channel | None | The applications that the hub may reach through the link (Section 6.4.16). Each entry names one application and the one TCP port that its record publishes. The hub needs an entry for a private route and for a public route. A public route also needs an entry in "Public ports" |

**Section 6.4.2, after the paragraph "Public ports".** Add:

> **Application channel.** **(proposed: OD-HOST-149)**
>
> - The member is `applicationChannels`, a list of at most 64 `{ "application": "<identifier>", "port": <1024 to 65535> }`.
>   It is empty after the install. An application has at most one entry. A file with no such member is read as an
>   empty list.
> - The administrator sets an entry with `anima-hosting-settings --channel <application>` and removes it with
>   `--no-channel <application>`. The writer copies the port from the record of the application and shows the name, the
>   identifier and the port before it writes. When the application publishes more than one TCP port, the administrator
>   also gives `--port <port>`.
> - The writer shows: "A person who controls the hub can then open this application. The application sees each request
>   as a request from a private address."
> - The ports that "Public ports" refuses are refused here too, and also 2375, 2376 and 10250.
> - The hub, the daemon and a request on the socket cannot set an entry (R-796). R-796 applies to the link, so a private
>   route also needs an entry. R-390 stays: only a public route needs the consent to be public.
> - The program reads the member again at least each 5 seconds, as it reads "Public ports". A change of it needs no start of
>   the program and does not stop container work. When an entry is removed, each of its streams ends within 10 seconds.
> - The writer leaves the member out of the file when the list is empty, so an older program can read the file.
> - The writer writes one line in the log of the machine for each change: who, the application, the port, on or off (SF-453).

**Section 4, after the paragraph "Graphics processors".** Add:

> **Application channels.** *Claim.*
>
> - `Claim` gains the member `applicationChannels`, an object `{ "machine", "channels" }`, as the applications program
>   answers on its socket in the same poll whose answer makes `applications` `on`.
> - `machine` is null, or the one reason why no application of this machine can have a channel. Each route of the machine then
>   has this reason, and `channels` is empty.
> - `channels` has one object `{ "application", "port", "state", "reason" }` for each entry of the setting, at most 64.
>   `state` is `ready` or `waiting`. `reason` is null for `ready`, and else one code of Section 6.4.16. An application that
>   is not in the list has the reason `off`.
> - The body limit of a claim with this member is 24 KiB, or 88 KiB when it also has `adopted`. When the hub refuses such a
>   claim as too large, the daemon leaves the member out for one hour.
> - The hub reads the member as absent when it has more than 64 entries, an application two times, a port out of range, an
>   unknown `state`, an entry together with a `machine` reason, or a `reason` that is null for `waiting` or not null for `ready`.
> - The member shows a state. It is not a proof: the link checks the proof of Section 6.4.16 for each stream, whatever
>   the claim says.
> - The hub reads the member of the newest committed claim of the device whose `applications` is `on`. It keeps the state in memory
>   for 2 minutes after that claim, and not in the database. A claim whose `applications` is `off` changes nothing. After
>   a start of the hub, each route waits until the next claim.
> - The hub writes an audit entry when the entries of a device change, and when a route first reaches an application after a
>   change (SF-453).

**Sections 6.4.6, 6.4.8, 6.4.9 and 6.4.15.** Add to each:

> Before the program stops, starts again, replaces or removes a container of an application, or puts back its data, it
> withdraws the channel of that application (Section 6.4.16).

**Section 2, the row `POST /work/v1/claim`.** Add: "24 KiB for a claim with the member `applicationChannels`, and 88 KiB with both
members".

**Section 6.4.5, the files of an application.** Add: "`files/deployment`: 32 random bytes that name this deployment (Section 6.4.16)".

**Section 6.4.11.** Add:

> The program and the forwarder write no nonce, no proof and no byte of a stream to a log. The folder of the channels is
> not a log that an item can read.

## Part 2. K10, a new Section 6.4.16

#### 6.4.16 The application channel

The application channel carries one TCP stream from the hub to one application, through the link. The hub names the
application only. No part of the path accepts a port, an address or a path from the hub. No byte goes to the application
before the link has a proof that the stream ends at the container that the program verified (R-835).

**The parts.**

| Part | Runs as | What it does |
| --- | --- | --- |
| The applications program | The administrator, on a system engine | Verifies the container, starts and ends the forwarder, writes the record |
| The forwarder | The user `anima-channel` | Answers the proof and passes the bytes to one loopback port of one container |
| The link | The accepted user of the daemon (Section 6.4.1) | Reads the record, checks the proof, then passes the bytes of the hub |
| The application | The user of its container | Sees a connection from the address of its own container |

**Which application can have a channel.** The program checks each rule before it starts a forwarder. It checks them again at
least each 5 seconds, and withdraws the channel when a rule fails. The first rule that fails gives the reason of the claim
(Section 4). The first four rules are for the machine, and the others are for one entry. During a
hold or a start of the forwarder (below) the reason is `not_running`.

| Rule | Reason |
| --- | --- |
| The engine is a system engine (Section 6.4.1) | `user_engine` |
| The identity of the hub in the recorded pair has the form `link:sha256:…` | `not_on_link` |
| The kernel is Linux 5.8 or later, and the user `anima-channel` obeys the rules below | `setup_incomplete` |
| The API version of the engine is one for which the list of the rights in Section 6.4.14 was read | `engine_not_known` |
| Exactly one publish rule of the final form has the port of the entry with the protocol `tcp`. Its `target` is `<target>` below | `port_not_published` |
| One container of that service exists, and it runs | `not_running` |
| The container runs the image digest of the last apply | `image_changed` |
| The container passes the list of the rights of Section 6.4.14. The mounts, `gpus` and `devices` that Section 6.4.4 permits also pass. The list "Terminal with more rights" has no effect here | `more_rights` |
| The network namespace of the container is not the namespace of the host and not the namespace of a different running container | `shared_network` |
| The container has an IPv4 address on a network | `no_address` |
| The forwarder started and is ready | `forwarder_failed` |

- An engine that does not answer for 15 seconds counts as a failed rule, with the reason `forwarder_failed`. A shorter wait
  changes nothing. One look reads the list of containers one time for all channels.
- An adopted project has no identifier of the hub, so it has no channel (Section 6.4.2).
- **(proposed: OD-HOST-148)** A container whose first process starts as root can have a channel. The rights that
  Section 6.4.14 permits do not let such a process leave its network namespace or reach a process of the host.

**The user `anima-channel`.** The install of the applications program makes it on ordinary Linux, and the image makes it on
AnimaOS, where it has a fixed high number. It has no shell, no password, no home folder and no group other than its own. No
unit and no other program of Anima runs as this user.
The program refuses a user with the identifier 0, the accepted user of the daemon, and a user that can connect to the
socket of the engine.

**The start of a forwarder.** There is one forwarder for each running container that has a channel. Its steps are in this
order:

1. The program inspects the container and opens a process handle (pidfd) for its first process. It reads the control group of
   that process and checks that it names the full identifier of the container. It checks that the handle still names a live
   process, then inspects the container again and applies the rules above to this second inspection. Thus a process number
   that the system used again cannot select a different process.
2. The program makes the socket `/run/anima-applications/channels/<launch>.sock` and listens on it. `<launch>` is 128
   random bits in lower-case hexadecimal, new for each start. The program makes the socket in the network namespace of the
   host, so the container does not see its name.
3. The program starts its own program file as the forwarder, with an empty environment. It gives the forwarder the socket,
   the process handle and two pipes, and no other open file. The ends of the pipes that the program keeps close when it
   starts a different program.
4. The forwarder joins the network namespace of the process handle, and no other namespace of the container. It compares the
   namespace with the one that the program checked.
5. The forwarder has one thread and removes its rights in this order. It sets `no_new_privs`, removes each capability from the
   bounding set, clears its groups, and changes its real, effective and saved group and user to `anima-channel`. It clears each
   other set of capabilities and checks that all are empty. It makes itself not dumpable and closes the process handle. Then a
   filter of system calls permits only these: accept; read, write, send and receive on open files; wait; close; `shutdown`;
   `getsockopt`; the change of an open file to non-blocking; the clock; random bytes; memory; the return from a signal; the end;
   and `socket` for TCP on IPv4 only, with `bind` and `connect`. It permits no signal to a different process, no `listen`, no new Unix socket, no start
   of a program, no open of a file, no trace and no change of a namespace. A step that fails ends the forwarder.
6. Only after step 5, the forwarder makes a new Ed25519 key pair in its memory. It gives only the public key to the program.
7. The program checks the process handle again, then writes the public key in the record.

The forwarder reads no byte from a socket before step 7. A step that fails ends the forwarder, and the program removes the
socket.

**The key of the launch.** The private key is only in the memory of the forwarder. It is never in a file, an argument, an
environment, a pipe, a log, the container, the link or the hub. It ends with the forwarder. The next forwarder has a new key.
The record has only the public key, so a program that reads the record cannot make a proof.

**The record.** `/run/anima-applications/channels/record.json` is a file of the identifier 0 and the group of the accepted user, with
mode `0640`. The folder
belongs to the identifier 0 with mode `0711`. Each socket belongs to the accepted user of the daemon with mode `0600`. The
folder is in memory (`/run`), so nothing of it stays after a start of the machine. The program deletes its content before it
verifies the first container. It replaces the record with a rename.

```json
{ "version": 1, "hub": "link:sha256:<64 hexadecimal characters>", "channels": [ {
  "application": "0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e",
  "installation": "<64 hexadecimal characters>",
  "deployment": "<64 hexadecimal characters>",
  "container": "<64 hexadecimal characters>",
  "launch": "<32 hexadecimal characters>",
  "port": 3001,
  "key": "<base64url of the public key, 32 bytes>"
} ] }
```

- `installation` is the SHA-256 of the recorded pair of the hub and the device. `deployment` is 32 random bytes that the
  program makes at each apply and each way back, and at the first launch when there is none. It keeps them in `files/` (Section
  6.4.5). It is never computed from the final form or from the
  environment file, because a hash of them helps a person to guess a password. `port` is the published port of the entry; no program of this path connects to it.
- The link refuses a record that is not a normal file, that does not belong to the identifier 0, that a group or others can
  write, that is larger than 64 KiB, or that has a member that it does not know. The same rule of owner and right to write
  applies to each folder above it.
- The record names no path. The link makes the path of the socket from `launch`.

**One stream.** Each line ends with a newline and has at most 1,024 bytes. Each side reads a line one byte at a time.

| Step | Who | Line or action |
| --- | --- | --- |
| 1 | Link | Reads the record again. Its `hub` must be the key of the hub that the link uses now. It finds the application, connects to the socket and checks that the socket belongs to the accepted user in a folder of the identifier 0 |
| 2 | Link | `channel1 <nonce> <application>`. `<nonce>` is 32 new random bytes in lower-case hexadecimal |
| 3 | Forwarder | Before it reads: the peer must be the accepted user (`SO_PEERCRED`). After it reads: the nonce must have its form and the application must be its own. Then `proof <signature>`, the base64url of 64 bytes |
| 4 | Link | Checks the signature with `key` of the record over the text below, with the hub that the link uses now. Then `go` |
| 5 | Forwarder | Connects to `127.0.0.1:<target>` in the network namespace of the container, from the own address of the container. Then `open` or `closed` |
| 6 | Both | After `open`, the bytes of the application |

The signature is over this UTF-8 text. Each line ends with one newline:

```
anima-application-channel-1
<nonce>
<hub>
<installation>
<deployment>
<container>
<launch>
<application>
<port>
```

- The limits: 2 seconds from step 1 to step 4, and 3 seconds for step 5. A line that is wrong or late closes the stream.
- **The source address.** The forwarder first binds the connection to the IPv4 address that the container has on its network.
  The program gives it this address from the inspection; with more than one network, it takes the first one by name. The application thus sees a private address, as it does through the
  published port, and not `127.0.0.1`. When the bind fails, the answer is `closed`. The look of
  each 5 seconds compares this address. A different or absent address withdraws the channel, and the program starts a new launch. The forwarder never connects with a loopback
  source, because some applications ask for no sign-in from there.
- The destination is always `127.0.0.1`, because only a process in this namespace can listen there.
- The forwarder has at most 64 streams at a time. Above that it answers `busy` in step 3, and the link says `refused`. The hub
  opens at most 16 for a device, so this limit is for other callers.
- It passes a half close. It resolves no name, and connects to no other port or address.

**The withdrawal.** The program withdraws a channel in this order: it takes the entry out of the record, removes the socket,
and closes the pipe of the forwarder. The forwarder then closes both sides of each stream and ends. The
program ends it by force after 2 seconds, and waits until the process ended. Only then does it do the next step. When the
process does not end in 10 seconds, each step except a `stop` fails with `step_failed` before its first change, and a `stop`
continues.

**The hold.** From the withdrawal until the end of the step, the program starts no forwarder for that application. The end of
the step is the stop, the start of the new version, or the clean-up after a failure. The wait for health is not a part of it.
Two steps can hold one application, and the last one releases it.

It withdraws:

- before each step of a program of Anima that stops, starts again, replaces or removes the container or puts back its data,
  also the migration from Podman;
- when the setting loses the entry, "Manage applications" goes off, or the pair of the hub changes;
- at once when the process handle shows that the first process of the container ended;
- when it ends itself. The forwarder also ends when the pipe closes with no message, so a fault of the program ends each
  stream.

**A new launch.** After a withdrawal and its hold, the program does all of the checks and the start again when the container runs. No person
acts, also when the restart policy of the engine started the container. It looks for a container that started at least each
5 seconds. Nothing of the earlier launch is used again.

**What this section does not protect.**

- It proves the container, not one process in it. When the application ends and a different process of the same container
  listens on the port, the proof passes.
- It does not protect from the administrator of the machine or from a program that can use Docker. Each can enter the
  container. A container that such a person adds to the network namespace later is found within 5 seconds, not at once.
- The link checks the proof, and the hub trusts the link. A program that runs as the accepted user of the daemon can take the
  place of the link, and then send the hub bytes of its choice for each application. It can also use the socket with no hub.
- The main protection is the folder, which only the identifier 0 can write. The signature also finds an old record, a wrong
  launch and a wrong hub.
- The application sees each stream from a private address. An application that trusts such addresses asks for no sign-in.
  Part 5 has the rule.
- The filter of the forwarder cannot check the address of a connection. A forwarder that is taken over could reach each address
  that its container can reach, and no more.
- A person who controls the hub reaches each application with a channel.

## Part 3. The requests of the link (HMD-048, HM-T12)

**The text of HMD-048.** After the sentence that ends "only when the port is in its list of open ports." add:

> For an application that the administrator opened (K10 Section 6.4.16), the hub link asks for the application and not for a
> port. The computer then connects to no TCP port. It passes the stream to the forwarder of that application, and only after
> the proof of Section 6.4.16.

**The link contract (HM-T12).** One request kind is added:

| Line | From, to | Form |
| --- | --- | --- |
| The dial socket of the hub | Hub → hub link | `application <link address> <application>` |
| The reverse stream | Hub link → computer | `application <application> <id>` |
| The answer of the computer, on a new stream to the open port | Computer → hub link | `<id> ok <port>`, `<id> refused`, `<id> closed`, or `<id> unproven` **(proposed: OD-HOST-88 b)** |
| The answer to each line `here` of the computer, on the reverse stream | Hub link → computer | `here` |
| The answer of the dial socket | Hub link → hub | `ok <port>` and then the bytes, or one word: `refused`, `closed`, `unproven`, `not_connected`, `timeout`, `bad_request` |

- `<application>` is a UUID of 36 lower-case characters. Each other value is refused.
- `<port>` is the port of the record. It selects nothing. The hub compares it with the port of the route (Part 4).
- `refused`: no entry in the record, a record that the link refuses, no connection to the socket, or `busy`. `closed`: the application
  does not listen. `unproven`: the proof is wrong, is late or does not come. The cause goes to the log of the machine, with no
  nonce and no proof.
- The link gives its answer only after step 5 of Section 6.4.16. The time for the full answer is less than the 10 seconds
  that the hub link waits.
- The link never changes an `application` request to an `open` request, and the hub never asks for the port after a failure.
- `ok` with no port is refused for an `application` request, and `ok <port>` is refused for each other request.
- An older computer does not answer the line, and the hub link then says `timeout`. An older hub link says `bad_request`.
- The link closes each of these streams within 5 seconds after it finds that it lost the reverse stream. A computer that has
  such a stream and gets no line `here` for 45 seconds counts the reverse stream as lost. So a loss with no error ends these
  streams at most 65 seconds later. No byte can pass during such a loss. An older computer ignores the line. An older hub link
  does not send it, and never asks for an application.
- A device that is a phone answers `refused`. Its other requests do not change.

## Part 4. K3, `routes`

**The row `routes` of the allowed dependencies.** In `targets`, `application_stream` takes the place of
`connect`. It makes the request `application` of Part 3. Only `door.rs` calls it (SF-459). No API key, no MCP tool and no check can make the request.

**The section "routes".** Add:

> **The identity of the application (K10 Section 6.4.16).** `Route::waits` gives, in this order: the proof of the name, the
> consent of the machine (public only), the record of the application, the identity of the listener **(proposed: OD-HOST-88
> a)**, the certificate. Each `web`, `tcp_stream` and `udp_stream` route waits for the identity unless the newest claim of the
> device says `ready` for the application and for the port of the route. A `udp_stream` route always waits, with
> `NO_PROOF_FOR_UDP`, and the hub refuses a new one until a proof for UDP exists. This changes HOST-050 and OD-HOST-48, which
> permit UDP to a machine that the hub reaches by its address. A redirect does not wait for it.
>
> The door reaches an application only with `application_stream`. It closes the stream with no byte when `<port>` is not the
> port of the route. A device whose address is not on the link waits with the reason `NOT_ON_LINK`; the door never connects to
> its port (R-835).
>
> The reason is the code of the claim in capital letters. `OFF`: `machine` is null and `channels` does not name the application.
> `PORT_NOT_PUBLISHED`: also `ready` with a different port. `NOT_REPORTED`: no member, no claim in 2 minutes, or an unknown code.
> `PROOF_FAILED`: the next paragraph. `routes` keeps this state, and `jobs` gives it to `routes` after the commit of the claim,
> as it does for `graphicsProcessors`.
>
> After `unproven`, `refused`, `timeout` or `bad_request`, the door opens no new stream to that application for 30 seconds, and
> its routes show the reason `PROOF_FAILED`. The table of the route proxy keeps their names in this time, because a name that
> leaves the table ends its streams. Streams that are open stay, because each had its own proof. In this time the
> door answers `unavailable`. The 30 seconds end early when a later claim said `waiting` and then `ready`.
>
> While a stream is open, the door reads its routes again with one read each second. When a route waits for a reason other than
> `PROOF_FAILED`, or is removed, the door closes both sides of each of its streams within 5 seconds.
>
> The limit of 16 streams of routes for each device stays. It keeps room for the sessions on the same link.

## Part 5. Applications that trust local addresses (R-802)

R-802 stays, with one change: for this path, its item 3 is read with the own address of the container in place of the gateway
address, because the forwarder uses that address. So the machine test shows that a request from there gets the sign-in. Until the test passes, the hub refuses a public route to an entry with the mark. The review of a private route to
such an entry says that each device on the network of Anima can open it with no sign-in.
