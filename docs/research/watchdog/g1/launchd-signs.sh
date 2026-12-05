#!/bin/sh
# G1 prototype, part 2 (watchdog.md, R-744): the signs of launchd for a stop by a person and for a
# failure (WDG-025), the states to wait for (WDG-023) and the right to restart a job (WDG-040), in
# the two domains of one user, gui/<uid> and user/<uid>. It reads `launchctl print` and the log of
# launchd (`log show`). It loads only its own jobs, ing.anima.g1.watch and ing.anima.g1.helper,
# and removes them at the end, also when the script is stopped. It never runs enable or disable.
# Usage: launchd-signs.sh <g1prog built for macOS> <work folder>
set -u
PROG=$1
WORK=$2
UID_NOW=$(id -u)
LABEL=ing.anima.g1.watch
HELPER=ing.anima.g1.helper
FAULT=$WORK/g1fault
PREDICATE='process == "launchd" AND (subsystem CONTAINS "/ing.anima.g1." OR eventMessage CONTAINS "ing.anima.g1.")'
mkdir -p "$WORK"

cleanup() {
	for domain in "gui/$UID_NOW" "user/$UID_NOW"; do
		launchctl bootout "$domain/$LABEL" 2>/dev/null
		launchctl bootout "$domain/$HELPER" 2>/dev/null
	done
}
trap cleanup EXIT
trap 'exit 1' INT TERM

now() { perl -MTime::HiRes=time -e 'printf "%.2f", time'; }
since() { echo "$(now) $1" | awk '{printf "%5.2f", $1 - $2}'; }

# The fields of `launchctl print` that a watchdog could read, on one line.
fields() {
	launchctl print "$1" 2>&1 |
		grep -E '^\s*(state|pid|runs|last exit code|last terminating signal|immediate reason|Could not find|Bad request)' |
		sed 's/^[[:space:]]*//' | tr '\n' ';'
}

# Reads the fields of $1 each 0.2 s for $2 seconds after the time $3. Prints a line only when the
# fields change.
watch_for() {
	last=""
	end=$(echo "$3 $2" | awk '{printf "%.2f", $1 + $2}')
	while [ "$(echo "$(now) $end" | awk '{print ($1 < $2)}')" = 1 ]; do
		line=$(fields "$1")
		if [ "$line" != "$last" ]; then
			printf 't+%ss %s\n' "$(since "$3")" "$line"
			last=$line
		fi
		sleep 0.2
	done
}

# Prints the lines of the launchd log about the jobs of this script since the time $1. The script
# reads the store with `log show`: `log stream` gave no line of launchd in this user's shell.
log_after() {
	sleep 2
	echo "-- launchd log:"
	/usr/bin/log show --start "$1" --style compact --predicate "$PREDICATE" 2>&1 |
		grep -v '^Filtering\|^Timestamp\|^Skipping' | cut -c12-
}

mark() { date '+%Y-%m-%d %H:%M:%S'; }

# Writes the job file $2 for the label $1 in the domain $3, with KeepAlive $4 and the rest as the
# program and its arguments. A job of the domain user/<uid> must have the session type Background.
plist() {
	label=$1 file=$2 domain=$3 keep=$4
	shift 4
	args=""
	for word in "$@"; do args="$args<string>$word</string>"; done
	session=""
	case $domain in user/*) session="<key>LimitLoadToSessionType</key><string>Background</string>" ;; esac
	cat >"$file" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>$label</string>
<key>ProgramArguments</key><array>$args</array>
<key>WorkingDirectory</key><string>$WORK</string>
<key>RunAtLoad</key><true/>
<key>KeepAlive</key>$keep$session
</dict></plist>
EOF
}

# Loads the watched job in the domain $1 with KeepAlive $2 and the program arguments in the rest.
job() {
	domain=$1
	keep=$2
	shift 2
	launchctl bootout "$domain/$LABEL" 2>/dev/null
	sleep 1
	plist "$LABEL" "$WORK/$LABEL.plist" "$domain" "$keep" "$@"
	launchctl bootstrap "$domain" "$WORK/$LABEL.plist" || echo "bootstrap $domain failed: $?"
	sleep 1
}

pid() { launchctl print "$1" 2>/dev/null | awk '/^\tpid = /{print $3}'; }

echo "== setup"
sw_vers | tr '\n' ' '
echo "$(uname -m); the shell of this script: session $(launchctl managername), uid $UID_NOW"
cat >"$WORK/g1fault.c" <<'EOF'
/* g1fault: a program that ends by a fault (segv) or by abort() after 2 s, or that waits for a
   signal and catches none (hold). */
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
int main(int argc, char **argv) {
  if (argc > 1 && strcmp(argv[1], "hold") == 0)
    for (;;) pause();
  sleep(2);
  if (argc > 1 && strcmp(argv[1], "abort") == 0) abort();
  volatile int *nowhere = (volatile int *)0;
  *nowhere = 1;
  return 0;
}
EOF
cc -O0 -o "$FAULT" "$WORK/g1fault.c" || exit 1
echo "override list of the user before: $(launchctl print-disabled "gui/$UID_NOW" | grep -c 'ing.anima.g1') line(s) for ing.anima.g1"

echo "== P1 the user domain: a job file with no session type"
plist "$LABEL" "$WORK/$LABEL.nosession.plist" "gui/$UID_NOW" '<false/>' "$PROG" serve
launchctl bootstrap "user/$UID_NOW" "$WORK/$LABEL.nosession.plist" 2>&1
echo "exit $?"
launchctl bootout "user/$UID_NOW/$LABEL" 2>/dev/null

echo "== P2 one label in two domains: user, then gui"
job "user/$UID_NOW" '<false/>' "$PROG" serve
plist "$LABEL" "$WORK/$LABEL.gui.plist" "gui/$UID_NOW" '<false/>' "$PROG" serve
launchctl bootstrap "gui/$UID_NOW" "$WORK/$LABEL.gui.plist" 2>&1
echo "exit $?"
launchctl bootout "user/$UID_NOW/$LABEL"

for DOMAIN in "gui/$UID_NOW" "user/$UID_NOW"; do
	T=$DOMAIN/$LABEL

	echo "== $DOMAIN K1 KeepAlive true, serve: launchctl kill SIGTERM (a person; the program exits 0)"
	job "$DOMAIN" '<true/>' "$PROG" serve
	sleep 10
	m=$(mark)
	t=$(now)
	launchctl kill SIGTERM "$T"
	watch_for "$T" 12 "$t"
	log_after "$m"

	echo "== $DOMAIN K2 KeepAlive true, plain: kill -TERM from a shell (the builtin of sh)"
	job "$DOMAIN" '<true/>' "$PROG" plain
	sleep 10
	m=$(mark)
	t=$(now)
	kill -TERM "$(pid "$T")"
	watch_for "$T" 12 "$t"
	log_after "$m"

	echo "== $DOMAIN K2b KeepAlive true, g1fault hold (catches no signal): kill -TERM from a shell (the builtin of sh)"
	job "$DOMAIN" '<true/>' "$FAULT" hold
	sleep 10
	m=$(mark)
	t=$(now)
	kill -TERM "$(pid "$T")"
	watch_for "$T" 3 "$t"
	log_after "$m"

	echo "== $DOMAIN K2c KeepAlive true, g1fault hold: /bin/kill -TERM (a program of its own)"
	job "$DOMAIN" '<true/>' "$FAULT" hold
	sleep 10
	m=$(mark)
	t=$(now)
	/bin/kill -TERM "$(pid "$T")"
	watch_for "$T" 3 "$t"
	log_after "$m"

	echo "== $DOMAIN K3 KeepAlive true, plain: kill -KILL from a shell"
	job "$DOMAIN" '<true/>' "$PROG" plain
	sleep 10
	m=$(mark)
	t=$(now)
	kill -KILL "$(pid "$T")"
	watch_for "$T" 12 "$t"
	log_after "$m"
	echo "-- all of launchctl print, with no environment block:"
	launchctl print "$T" | awk '/environment = \{/ {skip = 1} !skip {print} skip && /^\t\}/ {skip = 0}'

	echo "== $DOMAIN K4 KeepAlive true, crash: the program exits 1 after 2 s"
	m=$(mark)
	t=$(now)
	job "$DOMAIN" '<true/>' "$PROG" crash 2 1
	watch_for "$T" 7 "$t"
	log_after "$m"

	echo "== $DOMAIN K5 KeepAlive true, g1fault: a write to address 0 after 2 s"
	m=$(mark)
	t=$(now)
	job "$DOMAIN" '<true/>' "$FAULT" segv
	watch_for "$T" 7 "$t"
	launchctl bootout "$T"
	log_after "$m"

	echo "== $DOMAIN K6 KeepAlive true, g1fault: abort() after 2 s"
	m=$(mark)
	t=$(now)
	job "$DOMAIN" '<true/>' "$FAULT" abort
	watch_for "$T" 7 "$t"
	launchctl bootout "$T"
	log_after "$m"

	echo "== $DOMAIN K7 KeepAlive true, serve, runs for 11 s: launchctl kickstart -k (the restart of WDG-021)"
	job "$DOMAIN" '<true/>' "$PROG" serve
	sleep 11
	m=$(mark)
	t=$(now)
	launchctl kickstart -k "$T"
	echo "kickstart -k: exit $?, returned at t+$(since "$t")s"
	watch_for "$T" 3 "$t"
	log_after "$m"

	echo "== $DOMAIN K7b KeepAlive true, serve, runs for 3 s: launchctl kickstart -k"
	job "$DOMAIN" '<true/>' "$PROG" serve
	sleep 2
	m=$(mark)
	t=$(now)
	launchctl kickstart -k "$T"
	echo "kickstart -k: exit $?, returned at t+$(since "$t")s"
	watch_for "$T" 2 "$t"
	log_after "$m"

	echo "== $DOMAIN K8 KeepAlive true, serve: launchctl bootout (a person)"
	m=$(mark)
	t=$(now)
	launchctl bootout "$T"
	echo "bootout: exit $?, returned at t+$(since "$t")s"
	watch_for "$T" 1 "$t"
	log_after "$m"
done

# Runs the helper job in the domain $1. It reads the job $2 and restarts it with kickstart -k.
helper() {
	launchctl bootout "$1/$HELPER" 2>/dev/null
	rm -f "$WORK/helper.out"
	cat >"$WORK/helper.sh" <<'EOF'
#!/bin/sh
# The helper of G1: what a job of the same user can do to the job $1. Writes to $2.
now() { perl -MTime::HiRes=time -e 'printf "%.2f", time'; }
{
	echo "helper: session $(launchctl managername), uid $(id -u)"
	launchctl print "$1" >/dev/null 2>&1
	echo "print $1: exit $?"
	t=$(now)
	launchctl kickstart -k "$1"
	echo "kickstart -k $1: exit $?, after $(echo "$(now) $t" | awk '{printf "%.2f", $1 - $2}') s"
	echo "pid after kickstart: $(launchctl print "$1" 2>/dev/null | awk '/^\tpid = /{print $3}')"
	launchctl kill SIGTERM "$1"
	echo "kill SIGTERM $1: exit $?"
	launchctl print system/com.apple.logd 2>&1 | grep -E '^\s*state =' | head -1 | sed 's/^[[:space:]]*/print system\/com.apple.logd: /'
	echo "done"
} >"$2" 2>&1
EOF
	plist "$HELPER" "$WORK/$HELPER.plist" "$1" '<false/>' /bin/sh "$WORK/helper.sh" "$2" "$WORK/helper.out"
	launchctl bootstrap "$1" "$WORK/$HELPER.plist" || echo "bootstrap $1 failed: $?"
	i=0
	while [ "$i" -lt 30 ] && ! grep -q '^done' "$WORK/helper.out" 2>/dev/null; do
		sleep 1
		i=$((i + 1))
	done
	cat "$WORK/helper.out"
	launchctl bootout "$1/$HELPER" 2>/dev/null
}

for PAIR in "gui gui" "user gui" "gui user"; do
	from=${PAIR% *}/$UID_NOW
	to=${PAIR#* }/$UID_NOW
	echo "== R a job in $from restarts the watched job in $to"
	job "$to" '<true/>' "$PROG" serve
	sleep 11
	before=$(pid "$to/$LABEL")
	m=$(mark)
	helper "$from" "$to/$LABEL"
	echo "pid before $before"
	log_after "$m" | grep -E 'caller|initiated|signaled|exited|Successfully spawned|^--'
	launchctl bootout "$to/$LABEL"
done

echo "== S the system domain, read by this shell (no root)"
launchctl print system/com.apple.logd 2>&1 | grep -E '^\s*(state|runs|last exit code) =' | head -3 | sed 's/^[[:space:]]*//'

echo "== A the oldest line of launchd in the log store, and the oldest line of any process"
echo "now: $(date '+%Y-%m-%d %H:%M:%S'); boot: $(sysctl -n kern.boottime | sed 's/.*} //')"
/usr/bin/log show --style compact --predicate 'process == "launchd"' --start "$(date -v-30d '+%Y-%m-%d %H:%M:%S')" 2>/dev/null | sed -n '2p' | cut -c1-23 | sed 's/^/launchd: /'
/usr/bin/log show --style compact --start "$(date -v-30d '+%Y-%m-%d %H:%M:%S')" 2>/dev/null | sed -n '2p' | cut -c1-23 | sed 's/^/any process: /'

echo "== W1 gui/$UID_NOW, KeepAlive SuccessfulExit=false, crash after 1 s with code 1, for 150 s"
m=$(mark)
t=$(now)
job "gui/$UID_NOW" '<dict><key>SuccessfulExit</key><false/></dict>' "$PROG" crash 1 1
watch_for "gui/$UID_NOW/$LABEL" 150 "$t"
echo "-- launchd log, the throttle lines:"
sleep 1
/usr/bin/log show --start "$m" --style compact --predicate "$PREDICATE" 2>&1 | grep -E 'Pushing respawn' | cut -c12-
launchctl bootout "gui/$UID_NOW/$LABEL"

echo "== end"
sleep 5
reports=$(find "$HOME/Library/Logs/DiagnosticReports" -maxdepth 1 -name 'g1fault-*.ips' -newer "$WORK/g1fault.c")
echo "crash reports of g1fault: $(echo "$reports" | grep -c 'g1fault')"
for report in $reports; do
	grep -Eo '"(type|signal)" ?: ?"(EXC_[A-Z_]+|SIG[A-Z]+)"' "$report" | head -2 | tr '\n' ' '
	echo
	rm -f "$report"
done
for domain in "gui/$UID_NOW" "user/$UID_NOW"; do
	echo "$domain/$LABEL: $(fields "$domain/$LABEL")"
done
echo "override list of the user after: $(launchctl print-disabled "gui/$UID_NOW" | grep -c 'ing.anima.g1') line(s) for ing.anima.g1"
