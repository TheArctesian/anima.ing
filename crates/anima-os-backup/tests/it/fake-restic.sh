#!/bin/sh
# Stands in for restic. Each test links to this file from its own folder and puts what restic
# would do in `behaviour` beside the link. A link and not a copy: Linux refuses to start a file
# that another thread still holds open for writing.
here=${0%/*}
printf '%s\n' "$@" >> "$here/arguments"
/usr/bin/env > "$here/environment"
# restic itself gets no PATH, so this one is not exported.
PATH=/usr/bin:/bin
. "$here/behaviour"
