#!/bin/sh
set -eu
[ "$1" = simctl ] && [ "$2" = --set ] && [ "$3" -ef . ] || exit 91
shift 3

runtime=com.apple.CoreSimulator.SimRuntime.iOS-26-5
type=com.apple.CoreSimulator.SimDeviceType.iPhone-17
udid=30a20d21-3995-4c07-9fe5-162da984f9d8
foreign=26cc156a-3da4-6a7d-9110-919f01531650

if [ "$1" = list ]; then
    [ "$#" = 3 ] && [ "$3" = -j ] || exit 92
    case "$2" in
        runtimes) printf '{"runtimes":[{"identifier":"%s","version":"26.5","isAvailable":true}]}' "$runtime" ;;
        devicetypes) printf '{"devicetypes":[{"identifier":"%s"}]}' "$type" ;;
        devices)
            printf '{"devices":{"%s":[{"udid":"%s","name":"Not a lease","deviceTypeIdentifier":"%s","state":"Shutdown"}' "$runtime" "$foreign" "$type"
            if [ -f name ]; then
                printf ',{"udid":"%s","name":"%s","deviceTypeIdentifier":"%s","state":"%s"}' "$udid" "$(cat name)" "$type" "$(cat power)"
            fi
            printf ']}}'
            ;;
        *) exit 93 ;;
    esac
    exit 0
fi

if [ "$1" = create ]; then
    [ "$#" = 4 ] && [ "$3" = "$type" ] && [ "$4" = "$runtime" ] || exit 94
    case "$2" in 'Anima Lease '*) ;; *) exit 95 ;; esac
    [ ! -f name ] || exit 96
    printf '%s\n' create >> mutations
    [ ! -f defer-create ] || exit 103
    printf '%s' "$2" > name
    printf '%s' Shutdown > power
    [ ! -f lose-create ] || exit 97
    printf '%s\n' "$udid"
    exit 0
fi

[ "$2" = "$udid" ] && [ -f name ] || exit 98
printf '%s\n' "$1" >> mutations
case "$1" in
    bootstatus)
        [ "$#" = 3 ] && [ "$3" = -b ] && [ ! -f fail-boot ] || exit 99
        printf '%s' Booted > power
        ;;
    listapps) [ "$#" = 2 ] && [ "$(cat power)" = Booted ] ;;
    io)
        [ "$#" = 5 ] && [ "$3" = screenshot ] && [ "$4" = --type=png ] || exit 104
        case "$5" in /*/screen.png) ;; *) exit 104 ;; esac
        [ "$(dirname "$5")/.." -ef ../screenshot-staging ] && [ "$(cat power)" = Booted ]
        cp test-screen.png "$5"
        ;;

    shutdown) [ "$#" = 2 ] && printf '%s' Shutdown > power ;;
    delete)
        [ "$#" = 2 ] && [ "$(cat power)" = Shutdown ] && [ ! -f fail-delete ] || exit 100
        rm name power
        [ ! -f lose-delete ] || exit 101
        ;;
    *) exit 102 ;;
esac
