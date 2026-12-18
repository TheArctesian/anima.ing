#!/bin/sh
set -eu
[ "$HOME" -ef . ] && [ "$ANDROID_AVD_HOME" -ef avds ] || exit 91
[ "$HOME" = "$ANDROID_USER_HOME" ] && [ "$HOME" = "$ANDROID_EMULATOR_HOME" ] || exit 92

case "$0" in
*/avdmanager)
    case "$1" in
    list) [ "$2" = device ] && [ "$3" = -c ] && printf '%s\n' pixel_9 ;;
    create)
        [ "$2" = avd ] && [ "$3" = -n ] && [ "$5" = -k ] && [ "$7" = -d ] && [ "$9" = -p ] || exit 93
        [ "$8" = pixel_9 ] && read -r answer && [ "$answer" = no ] || exit 94
        case "$4" in anima_*) ;; *) exit 95 ;; esac
        target=${10}
        [ "$target" = "$ANDROID_AVD_HOME/$4.avd" ] || exit 96
        printf '%s\n' create >> calls
        mkdir "$target"
        printf 'path=%s\n' "$target" > "$ANDROID_AVD_HOME/$4.ini"
        image=$(printf '%s' "$6" | tr ';' /)
        printf 'hw.device.name=%s\nimage.sysdir.1=%s/\n' "$8" "$image" > "$target/config.ini"
        ;;
    delete)
        [ "$2" = avd ] && [ "$3" = -n ] || exit 97
        case "$4" in anima_*) ;; *) exit 98 ;; esac
        printf '%s\n' delete >> calls
        rm -r "$ANDROID_AVD_HOME/$4.avd" "$ANDROID_AVD_HOME/$4.ini"
        ;;
    *) exit 99 ;;
    esac
    ;;
*/emulator)
    [ "$1" = -avd ] && [ "$3" = -ports ] && [ "$5" = -no-window ] && [ "$6" = -no-snapshot ] || exit 100
    [ "$ADB_USB" = 0 ] && [ "$ADB_EMU" = 0 ] && [ "$ADB_MDNS" = 0 ] || exit 101
    printf '%s\n' emulator >> calls
    # A concurrent name probe must see either no file or a complete AVD name.
    printf '%s\n' "$2" > running.tmp
    mv running.tmp running
    exec /bin/sleep 180
    ;;
*/adb)
    [ "$ADB_USB" = 0 ] && [ "$ADB_EMU" = 0 ] && [ "$ADB_MDNS" = 0 ] || exit 102
    if [ "$3" = nodaemon ]; then
        [ "$1" = -P ] && [ "$2" = "$ANDROID_ADB_SERVER_PORT" ] && [ "$3" = nodaemon ] && [ "$4" = server ] || exit 103
        exec /usr/bin/python3 -c 'import socket,sys,time; s=socket.socket(); s.bind(("127.0.0.1",int(sys.argv[1]))); s.listen(); time.sleep(180)' "$ANDROID_ADB_SERVER_PORT"
    fi
    [ "$1" = -P ] && [ "$2" = "$ANDROID_ADB_SERVER_PORT" ] && [ "$3" = -s ] || exit 104
    case "$4" in emulator-*) ;; *) exit 105 ;; esac
    if [ "$5" = emu ] && [ "$6" = avd ] && [ "$7" = name ]; then
        cat running
    elif [ "$5" = shell ] && [ "$6" = getprop ] && [ "$7" = sys.boot_completed ]; then
        printf '%s\n' boot >> calls
        printf '%s\n' 1
    elif [ "$5" = exec-out ] && [ "$6" = screencap ] && [ "$7" = -p ]; then
        printf '%s\n' shot >> calls
        cat test-screen.png
    else
        exit 106
    fi
    ;;
*) exit 107 ;;
esac
