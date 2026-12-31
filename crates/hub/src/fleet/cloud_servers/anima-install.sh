#!/bin/sh
# The one-line installation of the link and of the daemon on a computer with no application
# (hosted-mode.md HM-T33, R-240 c). It installs for the user who runs it, with no administrator
# password: the link as a unit of the user (HMD-058), joined to the hub with the invite of the
# install code, and the daemon enrolled at the socket of that link (HMD-053, HMD-054).
#
#   anima-install --version <version> --target <target> --link-sha256 <hex> --daemon-sha256 <hex>
#                 [--applications-sha256 <hex> --hosting-settings-sha256 <hex>] [--no-hosting]
#                 [--from <folder>] [--enable-linger]
#       The install code (`anima link install <name>`) is asked at the terminal, with no echo,
#       or read from standard input when that is not a terminal. It is never an argument, which
#       other users of the computer can read (LNK-008), and never in the history of the shell.
#       --enable-linger explicitly permits Linux lingering for this user (all user units):
#       start at boot and continue after logout. No password or elevation is attempted.
#       The two hosting programs go beside the daemon, which runs them from there. Then
#       `anima-daemon applications setup` asks at the terminal whether this computer hosts
#       applications. With no terminal, or with --no-hosting, nothing is asked and hosting stays
#       as it is. A line of a release that has no hosting programs does not name them.
#   anima-install --host-for <user> --daemon-sha256 <hex> --applications-sha256 <hex>
#                 --hosting-settings-sha256 <hex>
#       For root on a Linux server, after the installation of <user>, a user with no administrator
#       rights: turns hosting on for the daemon of <user>, and installs Docker when it is missing.
#       It asks nothing. Root runs only copies of its own that have these SHA-256 values.
#   anima-install --remove
#       Stops and removes the two units, the programs, the token and the key of the link,
#       when this script installed them. It first asks to turn hosting off, which needs the
#       password of an administrator; when nobody gives it, it prints the commands that do it.
#
# The release publishes this file as install/<version>/anima-install.sh. The line pins this
# file by its SHA-256, and this file pins each program by the SHA-256 of the line: nothing of an
# unknown version is run. <target> is linux-x86_64 or darwin-universal; the programs are at
# https://releases.anima.ing/<target>/<version>/, or below <folder> with the same layout.
#
# A second run with a new install code updates the programs, also the hosting programs that the
# system runs, and enrols the daemon again; it joins the link only when this computer has not joined yet. The secrets of the run (the invite,
# the claim and the enrolment code) go from one program to the next on standard input and never
# reach an argument, a file or the output. The claim goes to the hub through the socket of the
# daemon, in a folder of this user only, never through the port of the link (K8 Section 1).
set -eu
umask 077

RELEASES=https://releases.anima.ing
CODE_PREFIX=anima-install.1.

say() { printf '%s\n' "anima-install: $1" >&2; }
refuse() { say "$1"; exit 1; }

not_root() {
    [ "$(id -u)" != 0 ] || refuse "run this as the user who uses the computer, not as root: it installs units of the user"
}

# The folders of this user, as the link of the application and the daemon name them.
folders() {
    [ -n "${HOME:-}" ] || refuse "no home folder: set HOME"
    case $(uname -s) in
        Darwin)
            SYSTEM=darwin
            OS=MACOS
            LINK_HOME="$HOME/Library/Application Support/anima-link"
            DAEMON_HOME="${ANIMA_DAEMON_HOME:-$HOME/Library/Application Support/anima-daemon}"
            ;;
        Linux)
            SYSTEM=linux
            OS=LINUX
            LINK_HOME="${XDG_DATA_HOME:-$HOME/.local/share}/anima-link"
            DAEMON_HOME="${ANIMA_DAEMON_HOME:-${XDG_CONFIG_HOME:-$HOME/.config}/anima-daemon}"
            ;;
        *) refuse "this computer is neither macOS nor Linux" ;;
    esac
    STATE="$LINK_HOME/state"
    LINK="$LINK_HOME/program/anima-link"
    DAEMON="$HOME/.local/bin/anima-daemon"
    SOCKET="$DAEMON_HOME/link.sock"
    # Written before this script enrols the daemon: the daemon of this user is then its own.
    OURS="$LINK_HOME/daemon-installed"
    APPLICATIONS="$HOME/.local/bin/anima-applications"
    HOSTING_SETTINGS="$HOME/.local/bin/anima-hosting-settings"
    HOSTING_OURS="$LINK_HOME/hosting-installed"
}

# The release target of this computer.
target_here() {
    case "$SYSTEM-$(uname -m)" in
        darwin-*) echo darwin-universal ;;
        linux-x86_64 | linux-amd64) echo linux-x86_64 ;;
        *) echo none ;;
    esac
}

# The file of the unit of the link of this user, or nothing when none is installed. The answer
# of `unit show` is one line of JSON; a file that this cannot read plainly stops the run, so that
# an installed unit is never taken for none.
link_unit_file() {
    shown=$("$1" unit show 2> /dev/null) || refuse "anima-link cannot say whether its unit is installed"
    case $shown in
        *'"installed":false'*) return 0 ;;
        *'"installed":true'*) ;;
        *) refuse "anima-link gave an answer about its unit that this script does not read" ;;
    esac
    file=$(printf '%s\n' "$shown" | sed -n 's/^{"installed":true,"file":"\([^"\\]*\)"}$/\1/p')
    [ -n "$file" ] || refuse "the unit of the link is installed, and its file is not a plain path: this script does not touch it"
    printf '%s\n' "$file"
}

# Whether the installed unit of the link is the one of this installation: its command line has
# the argument -state with exactly the state folder of this installation. So a removal never
# takes the unit of the application.
our_link_unit() {
    file=$(link_unit_file "$1") || exit 1
    [ -n "$file" ] && [ -f "$file" ] || return 1
    awk -v state="$STATE" '
        { line = $0; gsub(/^[ \t]+|[ \t]+$/, "", line) }
        previous == "<string>-state</string>" && line == "<string>" state "</string>" { found = 1 }
        index($0, "\"-state\" \"" state "\" ") { found = 1 }
        { previous = line }
        END { exit !found }
    ' "$file"
}

# Whether a unit of the link that is not the one of this installation is installed.
other_link_unit() {
    installed=$(link_unit_file "$1") || exit 1
    [ -n "$installed" ] && ! our_link_unit "$1"
}

sha256_of() {
    if command -v sha256sum > /dev/null 2>&1; then
        sha256sum "$1" | cut -d ' ' -f 1
    else
        shasum -a 256 "$1" | cut -d ' ' -f 1
    fi
}

# fetch <program> <sha256> <into>: the file of the release, checked before it is kept.
fetch() {
    if [ -n "$FROM" ]; then
        cp "$FROM/$TARGET/$VERSION/$1" "$3" || refuse "$1 is not in $FROM/$TARGET/$VERSION"
    else
        curl -fsSL --proto '=https' --proto-redir '=https' --retry 3 \
            "$RELEASES/$TARGET/$VERSION/$1" -o "$3" || refuse "$1 $VERSION could not be downloaded"
    fi
    [ "$(sha256_of "$3")" = "$2" ] || refuse "$1 $VERSION is not the file of the line: its SHA-256 differs. Nothing was installed."
    chmod 0755 "$3"
}

# place <file> <destination>: a new file of its own beside the destination (mktemp never follows
# a link that is there), renamed into place, so that a program that runs keeps its file of before.
place() {
    folder=$(dirname "$2")
    mkdir -p "$folder"
    new=$(mktemp "$folder/.anima-install.XXXXXX")
    cp "$1" "$new"
    chmod 0755 "$new"
    mv -f "$new" "$2"
}

check_sums() {
    if [ -z "$APPLICATIONS_SHA256$HOSTING_SETTINGS_SHA256" ]; then
        set -- "$LINK_SHA256" "$DAEMON_SHA256"
    else
        set -- "$LINK_SHA256" "$DAEMON_SHA256" "$APPLICATIONS_SHA256" "$HOSTING_SETTINGS_SHA256"
    fi
    for SUM in "$@"; do
        echo "$SUM" | grep -Eq '^[0-9a-f]{64}$' || refuse "a SHA-256 is not 64 small hex characters"
    done
}

fetch_hosting() {
    [ -n "$APPLICATIONS_SHA256" ] || return 0
    fetch hosting/anima-applications "$APPLICATIONS_SHA256" "$WORK/anima-applications"
    fetch hosting/anima-hosting-settings "$HOSTING_SETTINGS_SHA256" "$WORK/anima-hosting-settings"
}

place_hosting() {
    [ -n "$APPLICATIONS_SHA256" ] || return 0
    : > "$HOSTING_OURS"
    place "$WORK/anima-applications" "$APPLICATIONS"
    place "$WORK/anima-hosting-settings" "$HOSTING_SETTINGS"
}

# `install` of the daemon asks about hosting too, so it is told not to: offer_hosting asks one time.
# The daemon of a release with no hosting programs does not know that option.
install_daemon() {
    if [ -n "$APPLICATIONS_SHA256" ]; then
        "$DAEMON" install --no-hosting
    else
        "$DAEMON" install
    fi
}

# The daemon asks its own question. No answer of it stops the installation, which is complete.
offer_hosting() {
    if [ -z "$APPLICATIONS_SHA256" ]; then
        say "this release has no hosting programs, so this computer cannot host applications yet."
        return 0
    fi
    if [ "$HOSTING" = no ]; then
        say "the hosting setup was skipped (--no-hosting)."
        return 0
    elif [ -t 0 ]; then
        if "$DAEMON" applications setup; then return 0; fi
        say "the hosting setup did not finish. This computer is still a device of the hub."
    elif (: < /dev/tty) 2> /dev/null; then
        if "$DAEMON" applications setup < /dev/tty; then return 0; fi
        say "the hosting setup did not finish. This computer is still a device of the hub."
    else
        say "there is no terminal, so the hosting setup did not run."
    fi
    say "to host applications on this computer, run: \"$DAEMON\" applications on (it needs administrator rights)"
}

# copy_of <program> <sha256>: a copy of the program of HOST_FOR in WORK, which only root can
# write. The user reads the file, with a limit of size and of time, because the user can have put
# a link or a pipe there.
copy_of() {
    timeout 120 runuser -u "$HOST_FOR" -- head -c 268435456 "$HOST_HOME/.local/bin/$1" > "$WORK/$1" 2> /dev/null ||
        refuse "$1 of the user $HOST_FOR could not be read"
    [ "$(sha256_of "$WORK/$1")" = "$2" ] || refuse "$1 of the user $HOST_FOR is not the file of the line: its SHA-256 differs. Nothing of it was run."
    chmod 0700 "$WORK/$1"
}

host_for() {
    [ "$(id -u)" = 0 ] || refuse "--host-for is only for root"
    [ "$(uname -s)" = Linux ] || refuse "--host-for is only for Linux"
    echo "$HOST_FOR" | grep -Eq '^[a-z_][a-z0-9_-]{0,31}$' || refuse "that is not the name of a user"
    for SUM in "$DAEMON_SHA256" "$APPLICATIONS_SHA256" "$HOSTING_SETTINGS_SHA256"; do
        echo "$SUM" | grep -Eq '^[0-9a-f]{64}$' || refuse "a SHA-256 is not 64 small hex characters"
    done
    ENTRY=$(getent passwd "$HOST_FOR") || refuse "there is no user $HOST_FOR"
    HOST_UID=$(printf '%s\n' "$ENTRY" | cut -d : -f 3)
    HOST_HOME=$(printf '%s\n' "$ENTRY" | cut -d : -f 6)
    case $HOST_UID in ''|0|*[!0-9]*) refuse "$HOST_FOR is not a user that can host" ;; esac

    # Not in /tmp, which can refuse to run a program.
    WORK=$(mktemp -d /var/lib/anima-host.XXXXXX) || refuse "no folder for the programs"
    trap 'rm -rf "$WORK"' EXIT
    trap 'exit 130' INT HUP TERM
    copy_of anima-daemon "$DAEMON_SHA256"
    copy_of anima-applications "$APPLICATIONS_SHA256"
    copy_of anima-hosting-settings "$HOSTING_SETTINGS_SHA256"
    "$WORK/anima-daemon" applications setup --user "$HOST_UID" < /dev/null || refuse "the hosting setup did not finish"
    say "this server hosts applications."
}

# A free port of 127.0.0.1 for the link, kept for the next run. No secret goes to this port.
link_port() {
    if [ -f "$LINK_HOME/port" ]; then
        cat "$LINK_HOME/port"
        return
    fi
    tries=0
    while [ $tries -lt 20 ]; do
        port=$(( $(od -An -N2 -tu2 /dev/urandom | tr -d ' ') % 20000 + 40000 ))
        if ! curl -s --max-time 2 -o /dev/null "http://127.0.0.1:$port/" 2> /dev/null; then
            echo "$port" > "$LINK_HOME/port"
            echo "$port"
            return
        fi
        tries=$((tries + 1))
    done
    refuse "no free port for the link"
}

# The install code: asked at the terminal with no echo, else the first line of standard input.
read_code() {
    CODE=""
    if [ -t 0 ]; then
        stty -echo < /dev/tty 2> /dev/null || refuse "cannot hide the install code at this terminal"
        printf 'Paste the install code and press Return: ' > /dev/tty
        IFS= read -r CODE < /dev/tty || true
        stty echo < /dev/tty 2> /dev/null || true
        printf '\n' > /dev/tty
    else
        IFS= read -r CODE || true
    fi
}

hosting_state() {
    "$DAEMON" applications state 2> /dev/null || echo unknown
}

# Before the daemon goes, because its command turns hosting off. The applications program runs as
# a service of the system, so it does not stop with the programs of this user.
hosting_off() {
    if [ ! -f "$HOSTING_OURS" ] || [ ! -x "$DAEMON" ] || [ "$(hosting_state)" != on ]; then return 0; fi
    if [ -t 0 ]; then
        "$DAEMON" applications off || true
    elif (: < /dev/tty) 2> /dev/null; then
        "$DAEMON" applications off < /dev/tty || true
    fi
    [ "$(hosting_state)" != off ] || return 0
    say "this computer still hosts applications: its service runs as part of the system. To stop and remove it, run these commands as an administrator:"
    if [ "$SYSTEM" = darwin ]; then
        cat >&2 <<'COMMANDS'
  sudo launchctl bootout system/ing.anima.applications
  sudo rm -f /Library/LaunchDaemons/ing.anima.applications.plist /Library/PrivilegedHelperTools/ing.anima.applications /Library/PrivilegedHelperTools/ing.anima.hosting-settings /private/etc/anima/applications.json
COMMANDS
    else
        cat >&2 <<'COMMANDS'
  sudo systemctl disable --now anima-applications.service
  sudo rm -f /etc/systemd/system/anima-applications.service /usr/local/libexec/anima/anima-applications /usr/local/libexec/anima/anima-hosting-settings /var/lib/anima-applications/settings.json /var/lib/anima-applications/control/hub-pair.json
  sudo systemctl daemon-reload
COMMANDS
    fi
}

remove() {
    folders
    not_root
    if [ -x "$LINK" ] && other_link_unit "$LINK"; then
        refuse "the application keeps the link of this computer: remove Anima with the application. Nothing was removed."
    fi
    hosting_off
    if [ -f "$OURS" ]; then
        if [ -x "$DAEMON" ]; then
            "$DAEMON" uninstall || say "the unit of the daemon could not be removed"
        fi
        rm -f "$DAEMON"
        rm -rf "$DAEMON_HOME"
    else
        say "the daemon of this user was not installed by this script: it stays."
    fi
    if [ -f "$HOSTING_OURS" ]; then
        rm -f "$APPLICATIONS" "$HOSTING_SETTINGS"
    fi
    if [ -x "$LINK" ] && our_link_unit "$LINK"; then
        "$LINK" unit remove || say "the unit of the link could not be removed"
    fi
    rm -rf "$LINK_HOME"
    say "removed. The hub still lists this computer: remove it in the devices of the hub."
}

linger_state() {
    loginctl --no-ask-password show-user "$LINGER_UID" -p Linger --value 2> /dev/null
}

linger_action() {
    say "enrollment remains installed. To configure lingering separately, run: loginctl enable-linger $LINGER_UID"
    say "if permission is denied, ask an administrator to authorize that command for this user; do not run this installer as root."
}

offer_linger() {
    if [ "$SYSTEM" != linux ]; then
        [ "$ENABLE_LINGER" = no ] || say "--enable-linger is Linux only; macOS uses LaunchAgents while you are logged in."
        return 0
    fi
    LINGER_UID=$(id -u) || refuse "cannot identify the current user for lingering"
    case $LINGER_UID in ''|0|*[!0-9]*) refuse "cannot identify the current user for lingering" ;; esac
    LINGER_STATE=$(linger_state) || LINGER_STATE=unknown
    case $LINGER_STATE in
        yes) say "lingering is already enabled for this user; no change made."; return 0 ;;
        no) ;;
        *) say "could not read the Linux lingering state; no change made."
           linger_action
           if [ "$ENABLE_LINGER" = yes ]; then return 1; fi
           return 0 ;;
    esac
    say "lingering starts the user service manager at boot and keeps it after logout. It affects all user units, not only Anima."
    if [ "$ENABLE_LINGER" = no ] && [ -t 0 ]; then
        printf 'Type yes to enable lingering: ' >&2
        LINGER_ANSWER=""
        if IFS= read -r LINGER_ANSWER && [ "$LINGER_ANSWER" = yes ]; then
            ENABLE_LINGER=yes
        fi
    fi
    if [ "$ENABLE_LINGER" = no ]; then
        say "lingering was not enabled. The units can stop at logout. Automation must opt in with --enable-linger; an install code is not consent."
        linger_action
        return 0
    fi
    if ! loginctl --no-ask-password enable-linger "$LINGER_UID" > /dev/null 2>&1; then
        say "could not enable lingering; no additional authorization was requested."
        linger_action
        return 1
    fi
    LINGER_STATE=$(linger_state) || LINGER_STATE=unknown
    if [ "$LINGER_STATE" != yes ]; then
        say "could not confirm lingering after the command; logout and boot operation are not confirmed."
        linger_action
        return 1
    fi
    say "lingering is enabled for this user. Check Anima from another computer after logout and reboot; those checks have not run here."
}

install_here() {
    folders
    not_root
    echo "$VERSION" | grep -Eq '^(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})$' || refuse "the version is not like 0.9.23"
    check_sums
    [ "$(target_here)" = "$TARGET" ] || refuse "the line is for $TARGET, and this computer is $(uname -s) $(uname -m). Make the line for this computer."
    if [ -f "$DAEMON_HOME/daemon.json" ] && [ ! -f "$OURS" ]; then
        refuse "a daemon of Anima is enrolled for this user already, by the application or by its own install. Remove it first; this script does not enrol over it."
    fi

    read_code
    case $CODE in
        "$CODE_PREFIX"*) ;;
        *) refuse "give the install code of \`anima link install\`" ;;
    esac
    REST=${CODE#"$CODE_PREFIX"}
    CLAIM=${REST%%.*}
    INVITE=""
    [ "$CLAIM" = "$REST" ] || INVITE=${REST#*.}
    echo "$CLAIM" | grep -Eq '^[A-Za-z0-9_-]{43}$' || refuse "that is not an install code"

    mkdir -p "$LINK_HOME" "$STATE" "$DAEMON_HOME"
    chmod 0700 "$LINK_HOME" "$STATE" "$DAEMON_HOME"
    WORK=$(mktemp -d "$LINK_HOME/download.XXXXXX")
    trap 'rm -rf "$WORK"' EXIT
    trap 'exit 130' INT HUP TERM
    fetch anima-link "$LINK_SHA256" "$WORK/anima-link"
    fetch anima-daemon "$DAEMON_SHA256" "$WORK/anima-daemon"
    fetch_hosting

    if other_link_unit "$WORK/anima-link"; then
        refuse "the application keeps the link of this computer: it installs the daemon by itself."
    fi
    if [ -f "$LINK_HOME/joined" ] && [ -n "$INVITE" ]; then
        refuse "this computer is on the link already. Make the install code with the name that it has on the hub, or run this with --remove first."
    fi
    if [ ! -f "$LINK_HOME/joined" ] && [ -z "$INVITE" ]; then
        refuse "the hub has a device of that name on its link already. Make the install code with a new name."
    fi

    place "$WORK/anima-link" "$LINK"
    place "$WORK/anima-daemon" "$DAEMON"
    place_hosting
    if [ -n "$INVITE" ]; then
        printf '%s\n' "$INVITE" | "$LINK" join -state "$STATE" > /dev/null || refuse "the link could not join the hub: the invite is used, expired or wrong"
        : > "$LINK_HOME/joined"
    fi

    PORT=$(link_port)
    "$LINK" unit install -state "$STATE" -listen "127.0.0.1:$PORT" -daemon-socket "$SOCKET" || refuse "the unit of the link could not be installed"
    waited=0
    until curl -fs --max-time 2 -o /dev/null --unix-socket "$SOCKET" "http://link/health"; do
        waited=$((waited + 1))
        [ $waited -lt 30 ] || refuse "the link does not reach the hub"
        sleep 1
    done

    # shellcheck disable=SC2016 # the $ names GraphQL variables, not shell ones
    QUERY='mutation ($claim: String!, $os: OperatingSystem!) { claimComputerEnrolment(claim: $claim, os: $os) { code } }'
    ANSWER=$(printf '{"query":"%s","variables":{"claim":"%s","os":"%s"}}' "$QUERY" "$CLAIM" "$OS" |
        curl -sS --max-time 30 -H 'Content-Type: application/json' --data-binary @- --unix-socket "$SOCKET" "http://link/graphql") ||
        refuse "the hub did not answer the claim"
    ENROL=$(printf '%s' "$ANSWER" | grep -Eo 'anima_enrol_[A-Za-z0-9_-]{22}' | head -n 1 || true)
    [ -n "$ENROL" ] || refuse "the hub refused the claim: it is used, expired or wrong. Make a new install code."
    : > "$OURS"
    printf '%s\n' "$ENROL" | "$DAEMON" enrol --hub "unix:$SOCKET" - > /dev/null || refuse "the daemon could not enrol"
    install_daemon > /dev/null || refuse "the unit of the daemon could not be installed"

    if [ -f "$0" ]; then
        cp "$0" "$LINK_HOME/anima-install.sh" 2> /dev/null || true
    fi
    say "this computer is a device of the hub, and its daemon reports while you are logged in."
    say "to remove it: sh \"$LINK_HOME/anima-install.sh\" --remove"
    offer_hosting
    offer_linger
}

# value <option> <count of the arguments left>: refuses an option with no value.
value() {
    [ "$2" -ge 2 ] || refuse "$1 needs a value"
}

VERSION=""
TARGET=""
LINK_SHA256=""
DAEMON_SHA256=""
APPLICATIONS_SHA256=""
HOSTING_SETTINGS_SHA256=""
HOSTING=yes
HOST_FOR=""
FROM=""
ACTION=install
ENABLE_LINGER=no
while [ $# -gt 0 ]; do
    case $1 in
        --version) value "$1" $#; VERSION=$2; shift 2 ;;
        --target) value "$1" $#; TARGET=$2; shift 2 ;;
        --link-sha256) value "$1" $#; LINK_SHA256=$2; shift 2 ;;
        --daemon-sha256) value "$1" $#; DAEMON_SHA256=$2; shift 2 ;;
        --applications-sha256) value "$1" $#; APPLICATIONS_SHA256=$2; shift 2 ;;
        --hosting-settings-sha256) value "$1" $#; HOSTING_SETTINGS_SHA256=$2; shift 2 ;;
        --host-for) value "$1" $#; HOST_FOR=$2; ACTION=host; shift 2 ;;
        --no-hosting) HOSTING=no; shift ;;
        --from) value "$1" $#; FROM=$2; shift 2 ;;
        --enable-linger) ENABLE_LINGER=yes; shift ;;
        --remove) ACTION=remove; shift ;;
        *) refuse "unknown argument $1" ;;
    esac
done

if [ "$ACTION" = remove ]; then
    remove
elif [ "$ACTION" = host ]; then
    host_for
else
    install_here
fi
