#!/usr/bin/env bash
# bash os/tests/nixos/two-drives/test-decide.sh
set -eu
source "$(dirname "$0")/../../../modules/start-drives/decide.sh"
answers() { # wanted, then the function and its arguments
  local wanted=$1 got
  shift
  got=$("$@")
  [ "$got" = "$wanted" ] || { echo "$*: $got, not $wanted" >&2; exit 1; }
}
expect() { answers "$1" decide "${@:2}"; }
expect both 100 - 100 -
expect both 101 - 100 -     # power cut between the two superblocks
expect both 100 - 101 -
expect one 140 - 100 -      # drive two was gone while the system ran
expect two 100 - 140 -
expect one 140 100 100 -    # drive one started alone, drive two came back
expect one 140 100 101 -
expect two 100 - 140 100
expect split 140 100 150 100
expect split 140 100 300 -  # drive two also went on, with no start of its own
expect split 300 - 140 100

# One drive is becoming a copy of the other. The generations do not count, so they are no argument.
job() { answers "$1" joining "${@:2}"; }
job none no - no -
job none no 100 no -        # no job: decide says which one is current
job none no 100 no 100
job one yes - no -          # turn on, cut off while the data is copied
job one yes 100 no -        # repair, cut off: the drive with the data ran alone before it
job two no - yes -          # the same, and the computer started from the new copy
job two no - yes 100
job split yes - no 100      # the new copy then ran alone
job split yes 100 no 100
job split no 100 yes -
job split yes - yes -       # no job writes this
echo "decide: ok"
