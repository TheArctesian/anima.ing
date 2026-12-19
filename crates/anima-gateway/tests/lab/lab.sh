#!/bin/bash
# The gateway lab (RA-076): real RDP and VNC servers in containers, for the tests in
# crates/anima-gateway/tests/it/lab/.
#
#   lab.sh up       build the images and start the servers
#   lab.sh test     start them and run the tests of the lab, one at a time, in a release build
#   lab.sh logs     print what each server wrote
#   lab.sh down     stop the servers
#   lab.sh remove   stop the servers and remove the images that this script built
#
# Needs Docker, or a program that answers as `docker` (ANIMA_LAB_ENGINE=podman). Each server
# listens on 127.0.0.1 only, on a port that the engine chooses; the tests ask the engine for it.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
engine=${ANIMA_LAB_ENGINE:-docker}
# The name of each container is also the name of its image, and of its folder after the prefix.
servers=(anima-lab-rdp-server anima-lab-vnc-server anima-lab-compat-lab)

publish() {
    case $1 in
        anima-lab-rdp-server) echo --publish 127.0.0.1::3389 ;;
        anima-lab-vnc-server) echo --publish 127.0.0.1::5900 --env VNC_SECURITY=VncAuth --env VNC_PASSWORD=secret12 ;;
        anima-lab-compat-lab)
            for port in 5901 5902 5903 5904 5905 5906 5907 5908 5911 5912 5921 5922; do
                echo --publish "127.0.0.1::$port"
            done
            ;;
    esac
}

# Each server is up when the program that the tests talk to runs.
ready() {
    case $1 in
        anima-lab-rdp-server) "$engine" exec "$1" pgrep -x xrdp >/dev/null 2>&1 ;;
        anima-lab-vnc-server) "$engine" exec "$1" pgrep -x xterm >/dev/null 2>&1 ;;
        anima-lab-compat-lab) [ "$("$engine" exec "$1" pgrep -c -x wayvnc 2>/dev/null)" = 2 ] ;;
    esac
}

up() {
    for server in "${servers[@]}"; do
        "$engine" build --tag "$server:local" "$here/${server#anima-lab-}" >&2
        "$engine" rm --force "$server" >/dev/null 2>&1 || true
        # shellcheck disable=SC2046 # each word of `publish` is one argument.
        "$engine" run --detach --name "$server" $(publish "$server") "$server:local" >/dev/null
    done
    for server in "${servers[@]}"; do
        for _ in $(seq 120); do ready "$server" && break; sleep 0.5; done
        ready "$server" || { echo "$server did not come up. Its log:" >&2; "$engine" logs "$server" >&2; exit 1; }
    done
    # The last server to come up is the slowest, a Wayland session: give it a moment to draw.
    sleep 2
    echo "The lab is up: ${servers[*]}."
}

down() {
    for server in "${servers[@]}"; do "$engine" rm --force "$server" >/dev/null 2>&1 || true; done
}

case "${1:-}" in
    up) up ;;
    test)
        up
        shift
        # An optimised build: the numbers of the bench are those of the gateway, not of a build
        # for debugging, and the test that reads the frames keeps up with them.
        ANIMA_GATEWAY_LAB=1 cargo nextest run --locked --release -p anima-gateway \
            --test-threads 1 --no-fail-fast -E 'test(/^lab::/)' "$@"
        ;;
    logs)
        for server in "${servers[@]}"; do
            echo "== $server"
            "$engine" logs "$server" 2>&1 || true
            "$engine" exec "$server" sh -c 'tail -n 50 /lab/*.log /var/log/xrdp*.log 2>/dev/null' || true
        done
        ;;
    down) down ;;
    remove)
        down
        for server in "${servers[@]}"; do "$engine" image rm "$server:local" >/dev/null 2>&1 || true; done
        ;;
    *)
        sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'
        exit 64
        ;;
esac
