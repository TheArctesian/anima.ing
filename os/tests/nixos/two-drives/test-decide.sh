#!/usr/bin/env bash
# bash os/tests/nixos/two-drives/test-decide.sh
set -eu
source "$(dirname "$0")/decide.sh"
expect() { # wanted, then the arguments of decide
  local wanted=$1 got
  shift
  got=$(decide "$@")
  [ "$got" = "$wanted" ] || { echo "decide $*: $got, not $wanted" >&2; exit 1; }
}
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
echo "decide: ok"
