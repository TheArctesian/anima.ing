# Gateway lab: real servers and a slow link

| Item | Value |
| --- | --- |
| Document | The results of the gateway lab of RA-076 on one computer |
| Date | 2026-12-18 |
| Owner | TRL-T6 of [connectivity-lessons-plan.md](../plans/connectivity-lessons-plan.md) (R-911) |
| Language | ASD-STE100 Simplified Technical English (STE) |
| Kind | Record. It adds no requirement (PLN-010). |

The gateway lab tests the built gateway (`anima-gateway`) against real servers in containers and
behind a slow link (RA-076). This record gives the results of one run on one computer. It did not
run on a machine of GitHub: HT-NEW-gatewaylab in [need-human-testing.md](../need-human-testing.md)
has that check.

## 1. What ran

- The computer: Linux (Pop!_OS 24.04, kernel 7.2.15), 28 processor threads, Docker 29.10.2. Four
  other agents used the computer at the same time; the load average was between 12 and 19. The
  times are therefore longer than on a free computer.
- The servers (`crates/anima-gateway/tests/lab/`): xrdp 0.9.21 with xorgxrdp 0.9.19 and TigerVNC
  1.12 (Debian 12, from Warpgate); TigerVNC 1.15 in eight security set-ups, x11vnc 0.9.17 in two
  set-ups and wayvnc 0.9.1 on sway in two set-ups (Debian 13, from OpenScreens). The base images
  are pinned by digest. The packages come from the Debian snapshot `20261215T000000Z` at fixed
  versions. The build of an image still reads the network (the snapshot); the content that it
  gets does not change.
- The tests (`crates/anima-gateway/tests/it/lab/`) start the built program
  (`anima-gateway listen 127.0.0.1:0`, a release build) and speak to it as the hub does. They read the desktop of
  each server from inside its container (`docker exec`): the clipboard, the typed text, the size
  of the screen and the keys that are down.
- The command: `crates/anima-gateway/tests/lab/lab.sh test`, which builds and starts the servers
  and runs the tests one at a time. The full run took 493 s after the images were built: 57 tests
  passed and 2 failed (Section 6.1).

## 2. The desktop of each server

| Server | Sign-in and frames | Keys | Clipboard to the desktop | Clipboard from the desktop | "ü" and "€" to the desktop | Resize |
| --- | --- | --- | --- | --- | --- | --- |
| xrdp 0.9.21, TLS | Yes; first frame 144 to 218 ms | Yes | Yes | Yes | "ü" and "€" | The view of 640 by 400 is scaled to 640 by 400, and the X screen of xrdp changes to 640 by 400 |
| TigerVNC 1.12, VNC password | Yes; first frame 6 to 16 ms | Yes | Yes | Yes | "ü" and "?" | Scaled to 533 by 400. A change of size inside the desktop ends the session (Section 6.1) |
| TigerVNC 1.15, VNC password | Yes; 14 ms | Not tested | Not tested | Not tested | Not tested | Scaled to 640 by 400. A change of size inside the desktop ends the session (Section 6.1) |
| TigerVNC 1.15, as installed | Yes; 20 ms | Not tested | Not tested | Not tested | Not tested | Not tested |
| TigerVNC 1.15, TLS and a user name (X509Plain, pinned) | Yes; 175 ms | Not tested | Not tested | Not tested | Not tested | Not tested |
| x11vnc 0.9.17, VNC password | Yes; first frame 168 to 1221 ms | Yes | Yes | Yes, at the second copy (Section 6.3) | An invalid byte and "?" (Section 6.2) | Scaled to 640 by 400. The size inside is not changed: its Xvfb screen offers one size only (RandR: 1280 by 800) |
| wayvnc 0.9.1, no sign-in | Yes; first frame 18 to 54 ms | Yes | Yes | Yes | An invalid byte and "?" (Section 6.2) | Scaled to 640 by 400, and a change of size inside the desktop reaches the client |

The first frame counts from the start of the handshake; the range is over the six sessions of the
server in one run. The checks: the background colour of the desktop is in the frames, and a new colour that is set
inside the desktop arrives in the frames. Typed text (letters of both cases, digits and the
punctuation of a shell) arrives in a file that the shell of the desktop writes. The clipboard is
read and written with `xclip` on X and `wl-paste` and `wl-copy` on Wayland; for x11vnc, which
keeps a text to itself until a program pastes it, the test reads the log of x11vnc.

## 3. Security

Each row is a refusal that a test asserts, unless the row says "recorded".

| Server | Case | Status | Reason that the gateway gives |
| --- | --- | --- | --- |
| TigerVNC 1.15, RA2, RA2_256 and RA2ne | As served | 515 | The device offers no sign-in method the gateway has |
| TigerVNC 1.15, X509Vnc | No pin | 515 | The device offers no sign-in method the gateway has |
| TigerVNC 1.15, X509Vnc | The pin | 515 | The sign-in did not finish |
| TigerVNC 1.15, X509Plain | No pin | 515 | The device offers no sign-in method the gateway has |
| TigerVNC 1.15, X509Plain | A different pin | 515 | The sign-in did not finish |
| TigerVNC 1.15, X509Plain | A wrong password | 769 | The device refused the sign-in |
| TigerVNC 1.15, VNC password | A wrong password | 769 | The device refused the sign-in |
| TigerVNC 1.15, VNC password | A user name | 771 | The device offers no sign-in method that uses a user name |
| TigerVNC 1.15, no sign-in | A password | 515 | The device offers no sign-in method the gateway has |
| TigerVNC 1.15, no sign-in | No password | None | Signs in and draws |
| xrdp 0.9.21 | NLA | 515 | The device does not offer the security the session must use |
| xrdp 0.9.21 | A different pin | 515 | The device's certificate is not the accepted one |
| xrdp 0.9.21 | Standard RDP security | 256 | Refused in the handshake |
| TigerVNC 1.15, as installed | A VNC password (recorded) | None | Signs in and draws |
| x11vnc 0.9.17, TLS (`-vencrypt only:nodh`) | The pin and a VNC password (recorded) | 515 | The sign-in did not finish |
| wayvnc 0.9.1, as Raspberry Pi OS sets it up | The pin and a user name (recorded) | None | Signs in and draws (VeNCrypt X509Plain, PAM) |
| xrdp 0.9.21 | A wrong password over TLS (recorded) | None | Draws (Section 6.4) |

The pin of xrdp is the SHA-256 of its certificate, which the container writes. The pinned
certificate of a real xrdp is accepted and a different pin is refused; R7 of
[s2-rdp-tasks.md](../plans/one-click/s2-rdp-tasks.md) did not check this.

## 4. Held keys after a connection closes (RA-061)

This measurement was made before RA-061 was built: then no gateway sent a release when a session ended. Task TRL-T9
of [connectivity-lessons-plan.md](../plans/connectivity-lessons-plan.md) built it in the relay of the hub (R-NEW-trlbuildall); the
lab connects to the gateway directly, so it still measures the servers alone. The test presses the left
Shift key, closes the connection, waits 2 s and reads the keys that the server holds down. Then a
second session presses and releases the key.

| Server | The probe saw the press | The key is down after the close | A second session releases it |
| --- | --- | --- | --- |
| xrdp 0.9.21 | Yes | Yes | Yes |
| TigerVNC 1.12 | Yes | No | Yes |
| x11vnc 0.9.17 | Yes | Yes | Yes |
| wayvnc 0.9.1 | Yes | No | Yes |

On X the probe reads `xinput query-state` of each device. On Wayland, `wev` writes each key that
it gets, and the pointer is over its window.

## 5. The slow link

### 5.1 Method

- The link is a TCP proxy on 127.0.0.1 in the test process, between the gateway and the server.
  The link between the hub and the gateway is not slow. The proxy needs no right in a container.
- Each direction holds each piece of bytes until its time: the latency of the profile, a jitter
  from a seeded number (SplitMix64), the time that the rate of the profile needs, and the stalls
  and the blackout of the profile. No piece leaves before the piece in front of it. The link holds
  at most 256 KiB in each direction, as the queue of a router does. The same seed gives the same
  times (`lab::shaping`, which runs in the normal gates).
- TCP has no loss, so the stalls and the cap take the place of the loss of TailRemote (3 % with
  80 ms).
- The profiles follow the tests and the benchmark of TailRemote (ideas only): one-way +40 ms and
  +160 ms; a round trip +240 ms; one-way +40 ms with a jitter of 30 ms; a cap of 4 Mbit/s; steps of
  20, 4 and 15 Mbit/s and of 20, 2 and 10 Mbit/s (each step from 0 s, 10 s and 16 s); Wi-Fi stalls
  of 60 to 120 ms every 0.55 to 2.8 s; a blackout of 3 s from 10 s.
- The numbers: the time from the start of the link to the first frame; for 20 keys, the time from
  the key to the next frame (the median and the 95th percentile); and with a busy picture, in each
  phase, the frames each second, the frozen gaps (no frame for more than 500 ms), the longest gap
  and the rate from the server. The busy picture is a terminal of 120 by 36 cells (about 720 by
  470 pixels) that shows random letters in random colours about 50 times each second.
- A frame is a `sync` of the gateway. The gateway sends at most one frame each 33 ms (its pace),
  so about 30 frames each second is the most. A server that sends less when the link is slow can
  keep the frames each second high: the frames then hold less change.
- The tests run in a release build. A first bench in a build for debugging gave about half the
  frames each second, and xrdp sent about 13 Mbit/s in place of about 90: the decoding and the
  encoding of the pictures in that build, not the link, set the numbers.
- The bounds that the tests assert are wide, so that a loaded machine of GitHub does not fail
  them: a first frame in 30 s; most keys show a frame; the 95th percentile below
  4 × one-way + 2 × jitter + 2 s; at least 1 frame each second in each phase but the blackout; a
  rate at most 15 % above the cap; the stream comes back within 5 s after the blackout.

### 5.2 Results

Each profile ran once for each server, in the release build. The first frame counts from the
start of the link, so it includes the handshake and the sign-in. For the profiles that change over
time, the bench measured no keys, only the busy picture.

The profiles with one phase (the busy picture for 8 s):

| Profile | Server | First frame (ms) | Key to frame, median (ms) | Key to frame, 95th percentile (ms) | Frames each second | Frozen gaps | Longest gap (ms) | Mbit/s from the server |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| clean | xrdp 0.9.21 | 206 | 8 | 8 | 26.4 | 0 | 104 | 86.45 |
| clean | TigerVNC 1.12 | 28 | 12 | 12 | 27.6 | 0 | 98 | 11.6 |
| one-way +40 ms | xrdp 0.9.21 | 837 | 89 | 89 | 27.5 | 0 | 100 | 50.07 |
| one-way +40 ms | TigerVNC 1.12 | 472 | 92 | 93 | 15.4 | 0 | 124 | 5.61 |
| one-way +40 ms, jitter 30 ms | xrdp 0.9.21 | 923 | 101 | 132 | 29.1 | 0 | 79 | 35.7 |
| one-way +40 ms, jitter 30 ms | TigerVNC 1.12 | 453 | 98 | 140 | 14.5 | 0 | 154 | 4.82 |
| round trip +240 ms | xrdp 0.9.21 | 2105 | 249 | 251 | 25.4 | 0 | 64 | 17.19 |
| round trip +240 ms | TigerVNC 1.12 | 1354 | 251 | 253 | 7.1 | 0 | 255 | 2.49 |
| one-way +160 ms | xrdp 0.9.21 | 2772 | 328 | 329 | 18.6 | 0 | 78 | 13.09 |
| one-way +160 ms | TigerVNC 1.12 | 1790 | 332 | 333 | 5.4 | 0 | 330 | 1.95 |
| 4 Mbit/s, one-way +20 ms | xrdp 0.9.21 | 532 | 48 | 50 | 29.2 | 0 | 39 | 4.01 |
| 4 Mbit/s, one-way +20 ms | TigerVNC 1.12 | 253 | 52 | 53 | 19.6 | 0 | 125 | 2.92 |
| Wi-Fi stalls of 60 to 120 ms every 0.55 to 2.8 s, one-way +20 ms | xrdp 0.9.21 | 518 | 48 | 49 | 28.0 | 0 | 97 | 88.2 |
| Wi-Fi stalls of 60 to 120 ms every 0.55 to 2.8 s, one-way +20 ms | TigerVNC 1.12 | 251 | 52 | 52 | 21.5 | 0 | 98 | 7.84 |

The profiles with three phases. The first phase starts 1 s after the session draws and ends at 10
s; the second phase is from 10 s to 16 s; the third from 16 s to 22 s. For the blackout, the second
phase holds the blackout of 3 s and the 3 s after it.

| Profile | Server | First frame (ms) | Phase | Frames each second | Frozen gaps | Longest gap (ms) | Mbit/s from the server | First frame after the blackout (ms) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 20, then 4, then 15 Mbit/s, one-way +10 ms | xrdp 0.9.21 | 340 | the first rate | 29.4 | 0 | 45 | 20.0 |  |
|  |  |  | the second rate | 29.5 | 0 | 39 | 4.02 |  |
|  |  |  | the third rate | 29.2 | 0 | 43 | 14.92 |  |
| 20, then 4, then 15 Mbit/s, one-way +10 ms | TigerVNC 1.12 | 138 | the first rate | 28.0 | 0 | 84 | 7.45 |  |
|  |  |  | the second rate | 26.8 | 0 | 58 | 3.36 |  |
|  |  |  | the third rate | 28.5 | 0 | 74 | 7.17 |  |
| 20, then 2, then 10 Mbit/s, one-way +10 ms | xrdp 0.9.21 | 313 | the first rate | 29.4 | 0 | 47 | 19.99 |  |
|  |  |  | the second rate | 16.2 | 0 | 69 | 2.05 |  |
|  |  |  | the third rate | 29.2 | 0 | 47 | 9.94 |  |
| 20, then 2, then 10 Mbit/s, one-way +10 ms | TigerVNC 1.12 | 138 | the first rate | 27.6 | 0 | 91 | 7.69 |  |
|  |  |  | the second rate | 17.0 | 0 | 91 | 1.84 |  |
|  |  |  | the third rate | 27.3 | 0 | 81 | 6.06 |  |
| a blackout of 3 s, one-way +20 ms | xrdp 0.9.21 | 519 | before the blackout | 27.0 | 0 | 106 | 87.39 |  |
|  |  |  | the blackout and 3 s after it | 12.3 | 1 | 2930 | 47.38 | 25 |
|  |  |  | after that | 27.8 | 0 | 98 | 93.85 |  |
| a blackout of 3 s, one-way +20 ms | TigerVNC 1.12 | 249 | before the blackout | 23.4 | 0 | 92 | 7.45 |  |
|  |  |  | the blackout and 3 s after it | 11.7 | 1 | 2994 | 3.98 | 34 |
|  |  |  | after that | 23.3 | 0 | 94 | 7.1 |  |

What the numbers show:

- The time from a key to its frame is the round trip of the link and about 10 ms (8 ms to 12 ms
  on a clean link). The jitter of 30 ms adds about 45 ms to the 95th percentile. The Wi-Fi stalls
  did not reach the 95th percentile in this run.
- The cap holds: in each capped phase the rate from the server is at or below the cap (4.02
  Mbit/s at 4, 2.05 at 2).
- At 2 Mbit/s the frames each second fall to about 16 (xrdp) and 17 (TigerVNC), and come back to
  about 29 and 27 at the next rate. No phase of a step had a frozen gap.
- After the blackout of 3 s, the first frame came 25 ms (xrdp) and 34 ms (TigerVNC) after its end,
  and the rate before and after it is the same. Each server had one frozen gap, the blackout
  itself (2930 ms and 2994 ms).
- The frames of TigerVNC fall with the round trip, though the link has no cap: 27.6 frames each
  second on a clean link, 15.4 at 80 ms, 7.1 at 240 ms and 5.4 at 320 ms (Section 6.5). xrdp
  keeps 18.6 to 29 frames each second.

## 6. Findings

### 6.1 A change of size inside a TigerVNC desktop ended the session

When `xrandr -s 1024x768` changes the screen of TigerVNC 1.12 or 1.15, the server sends one
update with two ExtendedDesktopSize rectangles of the same size (seen in a capture of the bytes
of TigerVNC 1.12). The gateway refused a second change of size in one update
(`Update::account_for` in `crates/anima-gateway/src/vnc.rs`, `Malformed::BadSize`) and ended the
session: status 515, "the device sent what its protocol does not allow". wayvnc sends one
rectangle, and its session follows the new size. In the run of Section 5, the tests
`lab::desktop::follows_a_resize::tigervnc` and `lab::desktop::follows_a_resize::tigervnc_1_15`
failed.

The gateway now takes a repeat of the first new size in one update as one change; a second,
different size still ends the session. The test
`vnc::limits::the_same_new_size_twice_in_one_update_is_one_resize` holds this.

### 6.2 wayvnc and x11vnc put the Latin-1 byte of "ü" on the clipboard as it is

The gateway sends the clipboard text to a VNC server in Latin-1 (RA-062 is not built). TigerVNC
changes "ü" to UTF-8 for its desktop. wayvnc and x11vnc put the byte 0xFC on the UTF-8 clipboard
of their desktop, which reads it as an invalid character. "€" is "?" on each VNC server, as RA-062
says. xrdp carries both characters.

### 6.3 x11vnc passes a copy on only after some seconds

x11vnc starts to watch the clipboard of its desktop some seconds after a client connects (its log
says "created selwin" 9 s after the connection). A text that is copied before that does not
arrive; the test copies a new text until one arrives, and records the count.

### 6.4 A wrong password to xrdp gives a screen, not a refusal

With a wrong password over TLS, the session does not end: the gateway gets frames from xrdp and
sends them. xrdp 0.9 shows its own sign-in window when the credentials of a connection fail; the
test did not look at the picture, so this record does not say what the frames showed. The hub
cannot tell this case from a session that signed in.

### 6.5 With VNC, the frames each second followed the round trip

The gateway asked a VNC server for the next update only when the last one had come
(`ask_for_update` after `Event::Updated` in `crates/anima-gateway/src/session/running.rs`). So it
got at most one update in each round trip: TigerVNC gave 15.4 frames each second at a round trip
of 80 ms, 7.1 at 240 ms and 5.4 at 320 ms, with no cap on the link. xrdp sends without a request
and kept 18.6 to 29 frames each second.

TRL-023 (`562527be2`) asks a VNC server for continuous updates and fences (rfbproto). A second run of
the bench of TigerVNC 1.12, with the same profiles and seeds, on the same machine (load average
about 4 to 12), gave:

| Profile | Frames each second before | After | Key to frame, median and 95th percentile, after |
| --- | --- | --- | --- |
| clean | 27.6 | 25.5 | 12 / 12 ms (before: 12 / 12) |
| one-way +40 ms | 15.4 | 26.9 | 92 / 93 ms (before: 92 / 93) |
| one-way +40 ms, jitter 30 ms | 14.5 | 21.2 | 96 / 130 ms (before: 98 / 140) |
| round trip 240 ms | 7.1 | 22.1 | 251 / 252 ms (before: 251 / 253) |
| one-way +160 ms | 5.4 | 18.9 | 332 / 333 ms (before: 332 / 333) |
| 4 Mbit/s | 19.6 | 21.5 | 52 / 53 ms (before: 52 / 53) |
| Wi-Fi stalls | 21.5 | 24.9 | 52 / 52 ms (before: 52 / 52) |
| 20, 2, 10 Mbit/s, at 2 Mbit/s | 17.0 | 18.0 | (no keys in this profile) |

The time from a key to its frame did not grow on a capped link: the server sends no faster than
the gateway answers its fences. The rate stayed under each cap (1.98 Mbit/s at 2 Mbit/s, 3.2 at 4).
The other 39 tests of the lab passed after the change, on each server.

## 7. What is not covered

- The run on a machine of GitHub (HT-NEW-gatewaylab).
- RA-062 (UTF-8 clipboard), RA-064 (keyboard layouts on RDP, which needs an xrdp with a layout
  other than US) and RA-068 are not built, so the lab does not test them. The lab does not yet
  show which servers offer the Extended Clipboard pseudo-encoding.
- NLA: xrdp 0.9.21 has no NLA, so the lab proves only the refusal.
- A slow link between the hub and the gateway, and loss of packets.
- Apple's Screen Sharing, krfb and Windows RDP.
