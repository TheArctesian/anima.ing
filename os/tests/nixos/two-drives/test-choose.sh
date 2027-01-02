#!/usr/bin/env bash
# bash os/tests/nixos/two-drives/test-choose.sh
# Runs the script of the start on drives that are only files: every program that touches a drive is
# a stand-in, and time passes only in `sleep`. It needs Linux and Bash 5, and no right of root.
set -u
here=$(cd "$(dirname "$0")" && pwd)
source "$here/fake-drives.sh"

case_of() { # title, then drive NAME FILESYSTEM DRIVES ID GENERATION ALONE JOINS, one line for each
  title=$1
  reset
  while read -ra words; do
    if [ "${#words[@]}" != 0 ]; then drive "${words[@]}"; fi
  done <<<"$2"
}

case_of "one drive" "a F 1 1 100 - -"
from a; gives "single S-a" "boot-a1 use-a2" 0
case_of "one drive with a boot partition that cannot be read" "a F 1 1 100 - -"
unreadable a; from a; gives "single S-a" "boot-a1 use-a2" 0
case_of "a job has not added the second drive yet" "a F 1 1 100 - b"
from a; gives "single S-a" "boot-a1 use-a2" 60
case_of "the other drive is missing" "a F 2 1 100 - -"
from a; gives "alone S-a missing" "boot-a1 use-a2" 60; holds esp/a1/anima-alone 100
case_of "a person allows one drive" "a F 2 1 100 - -"
person=START; from a; gives "alone S-a missing" "boot-a1 use-a2" 61
case_of "both" "a F 2 1 100 - -
b F 2 2 101 - -"
from b; gives both "boot-b1 use-a2 use-b2" 0
case_of "an old copy" "a F 2 1 140 100 -
b F 2 2 100 - -"
from b; gives "alone S-a old-copy" "boot-a1 use-a2" 0; holds log "scan --forget .*/b2"
case_of "each ran alone" "a F 2 1 140 100 -
b F 2 2 300 - -"
from a; gives "stopped split" "" 0
case_of "another installation" "a F 1 1 140 - -
b G 1 1 140 - -"
from a; gives "stopped foreign" "" 0
case_of "no system on the drive that started" "a F 1 1 140 - -"
from b; gives "stopped no-system" "" 60
case_of "a boot partition of two cannot be read" "a F 2 1 140 - -
b F 2 2 140 - -"
unreadable b; from a; gives "stopped unread" "" 0

# A job is at work.
case_of "a replace goes on" "a F 2 1 140 100 b
b F 2 0 139 - -"
from a; gives "joining S-a S-b" "boot-a1 use-a2 use-b2" 0
case_of "the start comes from the new copy" "a F 2 1 140 100 b
b F 2 2 140 - -"
from b; gives "joining S-a S-b" "boot-b1 use-a2 use-b2" 0
case_of "the new copy ran alone" "a F 2 1 140 100 b
b F 2 2 140 130 -"
from a; gives "stopped split" "" 0
case_of "a cut while the second drive is added" "a F 1 1 99 - b
b F 2 2 100 - -"
from a; gives "joining S-a S-b" "boot-a1 use-a2 use-b2" 0
case_of "a third drive is filled and the old copy is here" "a F 2 1 140 100 b
b F 2 0 140 - -
c F 2 2 100 - -"
from c; gives "joining S-a S-b" "boot-a1 use-a2 use-b2" 0; holds log "scan --forget .*/c2"
case_of "a drive that works is replaced" "a F 2 1 140 - b
b F 2 0 140 - -
c F 2 2 140 - -"
from c; gives "joining S-a S-b" "boot-c1 use-a2 use-b2 use-c2" 0

# The kernel refuses the target of a replace that has ended, at any generation.
for generation in 139 140; do
  case_of "a replace has ended, target at $generation" "a F 2 1 140 100 b
b F 2 0 $generation - -"
  refused=b2; from a; gives "alone S-a old-copy" "boot-a1 use-a2" 0; holds log "scan --forget .*/b2"
done
case_of "a replace of a drive that works was cancelled" "a F 2 1 140 - b
b F 2 0 140 - -
c F 2 2 140 - -"
refused=b2; from a; gives both "boot-a1 use-a2 use-c2" 0
case_of "only the target of a replace is here" "b F 2 0 140 - -"
from b; gives "stopped unfinished" "" 60
case_of "the target and an old copy, without the drive that fills it" "b F 2 0 140 - -
c F 2 2 100 - -"
from c; gives "stopped unfinished" "" 60

# The same number twice.
case_of "a third drive took the place of an old one" "a F 2 1 140 - -
b F 2 2 140 - -
c F 2 2 100 - -"
from a; gives both "boot-a1 use-a2 use-b2" 0; holds log "scan --forget .*/c2"
case_of "the same, before the marks are gone" "a F 2 1 140 100 b
b F 2 2 140 - -
c F 2 2 100 - -"
from c; gives "joining S-a S-b" "boot-a1 use-a2 use-b2" 0
case_of "the old one ran alone" "a F 2 1 140 - -
b F 2 2 140 - -
c F 2 2 120 100 -"
from a; gives "stopped split" "" 0
case_of "the new and the old one without the first drive" "b F 2 2 140 - -
c F 2 2 100 - -"
from b; gives "alone S-b missing" "boot-b1 use-b2" 60
case_of "an exact copy" "a F 2 1 140 - -
b F 2 1 140 - -"
from a; gives "stopped copy" "" 60
case_of "an older copy of a system on one drive" "a F 1 1 140 - -
b F 1 1 100 - -"
from a; gives "stopped copy" "" 0

# The firmware kept nothing of what the loader said.
case_of "no word from the loader, one system" "a F 1 1 100 - -"
gives "single S-a" "boot-a1 use-a2" 10; holds kmsg "only one for 10 seconds"
case_of "no word from the loader, a second system comes late" "a F 1 1 100 - -
b G 1 1 100 - -"
comes b 9; gives "stopped loader" "" 60
case_of "no word from the loader, the system comes near the end of the wait" "a F 1 1 100 - -"
comes a 55; gives "single S-a" "boot-a1 use-a2" 65
case_of "no word from the loader, a job has not added the second drive yet" "a F 1 1 100 - b"
gives "single S-a" "boot-a1 use-a2" 60
case_of "the loader did say, and its system comes late" "a F 1 1 100 - -"
comes a 20; from a; gives "single S-a" "boot-a1 use-a2" 20
case_of "no word from the loader, two systems" "a F 1 1 100 - -
b G 1 1 100 - -"
gives "stopped loader" "" 60
case_of "no word from the loader, one of two drives" "a F 2 1 100 - -"
gives "stopped loader" "" 60

# No end of the script may leave the mounts waiting.
case_of "udev stays busy" "a F 1 1 100 - -"
fault busy; from a; gives "single S-a" "boot-a1 use-a2" 0
case_of "the link never comes" "a F 1 1 100 - -"
fault nolink; from a; gives "stopped link" "boot-a1 use-a2" 0
case_of "a program that must work fails" "a F 1 1 100 - -"
fault broken; from a; variable LoaderBootCountPath; gives "stopped unexpected" "" ""
holds log "systemctl --no-block reboot"
case_of "a trial that stops goes back" "a F 1 1 140 - -
b G 1 1 1 - -"
from a; variable LoaderBootCountPath; gives "stopped foreign" "" 0
holds log "systemctl --no-block reboot"
case_of "a trial without firmware variables goes back" "a F 2 1 140 - -"
entry a 'anima-candidate+1-1.conf'; gives "stopped loader" "" 60
holds log "systemctl --no-block reboot"
case_of "a version that worked does not restart" "a F 2 1 140 - -"
entry a anima-candidate.conf; gives "stopped loader" "" 60; lacks log systemctl

[ "$failed" = 0 ] || { echo "choose: $failed of $count cases failed" >&2; exit 1; }
echo "choose: ok, $count cases"
