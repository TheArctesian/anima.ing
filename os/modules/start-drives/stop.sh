# What the two scripts of the start share: messages for a person, and the stop.
state=/run/anima-drives
mkdir -p "$state"

say() { echo "<6>anima-drives: $*" >/dev/kmsg || true; }
show() { # for a person: above the console log level, and not behind the splash screen
  if command -v plymouth >/dev/null; then plymouth quit 2>/dev/null || true; fi
  echo "<2>anima-drives: $*" >/dev/kmsg || true
}
tag() { blkid -c /dev/null -s "$2" -o value "$1" || true; }

asked_for() { # the system that the loader asks for
  local words word
  read -ra words </proc/cmdline || true
  for word in "${words[@]}"; do
    case $word in init=*) echo "${word#init=}" ;; esac
  done
}

# Whether the loader counts this start, because the system is a new version on trial. It says so in
# a firmware variable. If the firmware kept none of them, the name of the boot entry has the counter.
on_trial() {
  local part init answer=no variables=/sys/firmware/efi/efivars id=4a67b082-0a4c-41cf-b6c7-440b29bb8c4f
  if [ -e "$variables/LoaderBootCountPath-$id" ]; then return 0; fi
  if [ -e "$variables/LoaderInfo-$id" ]; then return 1; fi
  init=$(asked_for)
  [ -n "$init" ] || return 1
  mkdir -p "$state/entries"
  for part in $(blkid -c /dev/null -t TYPE=vfat -o device); do
    case $(tag "$part" LABEL) in ANIMA_EFI | ANIMA_EFI2) ;; *) continue ;; esac
    mount -t vfat -o ro "$part" "$state/entries" || continue
    if awk -v want="init=$init" '{ for (i = 1; i <= NF; i++) if ($i == want) found = 1 } END { exit !found }' \
      "$state"/entries/loader/entries/anima-candidate+*.conf 2>/dev/null; then answer=yes; fi
    umount "$state/entries"
  done
  [ "$answer" = yes ]
}

finished=''
stopped() { # reason message
  set +e
  finished=yes
  echo "stopped $1" >"$state/state"
  show "stopped: $2"
  # The loader counts the starts of a new version. After two of them it uses the previous one.
  if on_trial; then
    show "This was a try of a new version. The computer restarts in 60 seconds."
    sleep 60
    systemctl --no-block reboot || systemctl --force reboot
  fi
}
# NixOS ends a script at the first command that fails. The mounts then wait with no limit, so that
# end must be a stop too.
unexpected() {
  if [ -z "$finished" ]; then
    stopped unexpected "The start failed before the system was ready. Restart the computer."
  fi
}
trap unexpected EXIT
trap 'finished=yes; exit 1' TERM
