# Runs in the initrd, before the system filesystem is mounted. Until it has chosen, the udev rule
# in start.nix keeps every member of that filesystem "not ready", so nothing can mount it.
#
# LABEL, WAIT_SECONDS and the function decide come from start.nix.
state=/run/anima-drives
mkdir -p "$state"

say() { echo "anima-drives: $*" >/dev/kmsg; }
stop() {
  echo "stopped $1" >"$state/state"
  say "stopped: $2 Nothing was changed on any drive."
  exit 1
}
name() { basename "$(readlink -f "$1")"; }
disk() { basename "$(dirname "$(readlink -f "/sys/class/block/$(name "$1")")")"; }
serial() { cat "/sys/class/block/$(disk "$1")/serial" 2>/dev/null || disk "$1"; }
field() { btrfs inspect-internal dump-super "$1" | awk -v key="$2" '$1 == key { print $2; exit }'; }
labelled() { blkid -c /dev/null -t "LABEL=$LABEL" -o device || true; }
filesystem() { blkid -c /dev/null -s UUID -o value "$1"; }

boot_partition() { # the boot partition on the drive of this member
  local part
  for part in /sys/class/block/"$(disk "$1")"/*/partition; do
    part=/dev/$(basename "$(dirname "$part")")
    if [ "$(blkid -c /dev/null -s TYPE -o value "$part")" = vfat ]; then
      echo "$part"
      return
    fi
  done
  return 1
}

alone_since() { # fails when the mark cannot be read, because "no mark" would then be a guess
  local part
  part=$(boot_partition "$1") || return 1
  mkdir -p "$state/boot"
  mount -t vfat -o ro "$part" "$state/boot" || return 1
  cat "$state/boot/anima-alone" 2>/dev/null || echo -
  umount "$state/boot"
}

# Written before the first mount, so there is no moment in which this drive has new data
# and nothing says so.
mark_alone() { # member generation
  local part
  part=$(boot_partition "$1") || return 1
  mkdir -p "$state/boot"
  mount -t vfat "$part" "$state/boot" || return 1
  if ! [ -s "$state/boot/anima-alone" ]; then
    { echo "$2" >"$state/boot/anima-alone.new" && sync "$state/boot/anima-alone.new" &&
      mv "$state/boot/anima-alone.new" "$state/boot/anima-alone" && sync -f "$state/boot"; } || {
      umount "$state/boot"
      return 1
    }
  fi
  umount "$state/boot"
}

use() { # boot partition, then the members
  local boot=$1 member
  shift
  : >"$state/boot-$(name "$boot")"
  for member; do : >"$state/use-$(name "$member")"; done
  udevadm trigger --action=change "$boot" "$@"
  udevadm settle --timeout=30
}

# Mounting takes every member that the kernel knows, so it must not know the old copy.
leave_out() { # old copy, then the member that is used
  btrfs device scan --forget "$1"
  if btrfs device ready "$2"; then stop old-copy "The old copy on the drive $(serial "$1") could not be left out."; fi
}

start_alone() { # member generation reason
  mark_alone "$1" "$2" || stop unmarked "The drive $(serial "$1") cannot record that it runs alone."
  echo "alone $(serial "$1") $3" >"$state/state"
  say "starting on one drive: $(serial "$1") ($3)"
  use "$(boot_partition "$1")" "$1"
}

udevadm settle --timeout=30
loader=/sys/firmware/efi/efivars/LoaderDevicePartUUID-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f
[ -r "$loader" ] || stop loader "The loader did not say from which drive it started."
started=/dev/disk/by-partuuid/$(tail -c +5 "$loader" | tr -d '\0' | tr '[:upper:]' '[:lower:]')

begin=$(cut -d. -f1 /proc/uptime)
while :; do
  members=() own='' foreign=''
  mapfile -t found < <(labelled)
  for member in "${found[@]}"; do
    if [ -e "$started" ] && [ "$(disk "$member")" = "$(disk "$started")" ]; then own=$member; fi
  done
  if [ -n "$own" ]; then
    system=$(filesystem "$own")
    for member in "${found[@]}"; do
      if [ "$(filesystem "$member")" = "$system" ]; then members+=("$member"); else foreign=$member; fi
    done
    expected=$(field "$own" num_devices)
  fi
  waited=$(($(cut -d. -f1 /proc/uptime) - begin))
  if [ -n "$own" ] && [ "${#members[@]}" -ge "$expected" ]; then break; fi
  if [ "$waited" -ge "$WAIT_SECONDS" ]; then break; fi
  sleep 1
done
echo "$waited" >"$state/waited"
# The rules for a drive that has just come also tell the kernel about it. Let them end first.
udevadm settle --timeout=30

[ -n "$own" ] || stop no-system "The drive that started has no Anima OS system."
[ -z "$foreign" ] || stop foreign "Another installation has the same name, on drive $(serial "$foreign")."

case "$expected:${#members[@]}" in
  1:1)
    echo "single $(serial "$own")" >"$state/state"
    use "$started" "$own"
    ;;
  2:1)
    start_alone "$own" "$(field "$own" generation)" missing
    ;;
  2:2)
    one=${members[0]} two=${members[1]}
    [ "$(field "$one" dev_item.devid)" != "$(field "$two" dev_item.devid)" ] ||
      stop copy "One of the drives $(serial "$one") and $(serial "$two") is a copy of the other."
    gen_one=$(field "$one" generation) gen_two=$(field "$two" generation)
    alone_one=$(alone_since "$one") || stop unread "The boot partition of the drive $(serial "$one") cannot be read."
    alone_two=$(alone_since "$two") || stop unread "The boot partition of the drive $(serial "$two") cannot be read."
    say "$(serial "$one") $gen_one $alone_one, $(serial "$two") $gen_two $alone_two"
    case $(decide "$gen_one" "$alone_one" "$gen_two" "$alone_two") in
      both)
        btrfs device scan "$one" "$two"
        echo "both" >"$state/state"
        use "$started" "$one" "$two"
        ;;
      one)
        leave_out "$two" "$one"
        start_alone "$one" "$gen_two" old-copy
        ;;
      two)
        leave_out "$one" "$two"
        start_alone "$two" "$gen_one" old-copy
        ;;
      *)
        stop split "The drives $(serial "$one") and $(serial "$two") each ran without the other. A person must choose one."
        ;;
    esac
    ;;
  *) stop layout "The system expects $expected drives and ${#members[@]} are here." ;;
esac
