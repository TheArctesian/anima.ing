# Runs in the initrd, before the system filesystem is mounted. Until it has chosen, the udev rule
# in start-drives.nix keeps every member of that filesystem "not ready", so nothing can mount it.
#
# LABEL, WAIT_SECONDS and ALONE_WITHOUT_PERSON come from start-drives.nix, the functions say, show
# and stopped from stop.sh, and joining and decide from decide.sh.
stop() {
  stopped "$1" "$2 Nothing was changed on any drive."
  exit 1
}
name() { basename "$(readlink -f "$1")"; }
disk() { basename "$(dirname "$(readlink -f "/sys/class/block/$(name "$1")")")"; }
serial() { # one word; SATA drives have no serial in sysfs
  local found
  found=$(cat "/sys/class/block/$(disk "$1")/serial" 2>/dev/null) ||
    found=$(lsblk --nodeps --noheadings --output SERIAL "/dev/$(disk "$1")" 2>/dev/null) || true
  found=$(echo "$found" | awk '{ $1 = $1; gsub(/ /, "_"); print }')
  echo "${found:-$(disk "$1")}"
}
field() { btrfs inspect-internal dump-super "$1" | awk -v key="$2" '$1 == key { print $2; exit }'; }
labelled() { blkid -c /dev/null -t "LABEL=$LABEL" -o device || true; }
tag() { blkid -c /dev/null -s "$2" -o value "$1" || true; }

boot_partition() { # the boot partition on the drive of this member
  local part
  for part in /sys/class/block/"$(disk "$1")"/*/partition; do
    part=/dev/$(basename "$(dirname "$part")")
    case $(tag "$part" TYPE):$(tag "$part" LABEL) in
      vfat:ANIMA_EFI | vfat:ANIMA_EFI2)
        echo "$part"
        return
        ;;
    esac
  done
  return 1
}

# Prints the two marks of this drive, "alone joining", each "-" when it is not there. Fails when
# they cannot be read, because "no mark" would then be a guess.
marks() {
  local part alone=- joins=-
  part=$(boot_partition "$1") || return 1
  mkdir -p "$state/boot"
  mount -t vfat -o ro "$part" "$state/boot" || return 1
  if [ -e "$state/boot/anima-alone" ]; then
    alone=$(tr -cd '0-9' <"$state/boot/anima-alone")
    alone=${alone:-0} # a damaged mark still says that this drive ran alone
  fi
  if [ -e "$state/boot/anima-joining" ]; then
    joins=$(tr '[:upper:]' '[:lower:]' <"$state/boot/anima-joining" | tr -cd '0-9a-f-')
  fi
  umount "$state/boot"
  echo "$alone ${joins:--}"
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

start_together() { # state, then the members
  local boot='' member
  echo "$1" >"$state/state"
  shift
  btrfs device scan "$@"
  for member; do
    if [ "$(disk "$member")" = "$(disk "$started")" ]; then boot=$started; fi
  done
  # The loader can come from a drive that is left out. Its boot files do not count then.
  use "${boot:-$(boot_partition "$1")}" "$@"
}

# Mounting takes every member that the kernel knows, so it must not know the old copy.
forget() {
  btrfs device scan --forget "$1" || stop old-copy "The old copy on the drive $(serial "$1") could not be left out."
}
leave_out() { # old copy, then the member that is used
  forget "$1"
  if btrfs device ready "$2"; then stop old-copy "The old copy on the drive $(serial "$1") could not be left out."; fi
}

start_alone() { # member generation reason
  mark_alone "$1" "$2" || stop unmarked "The drive $(serial "$1") cannot record that it runs alone."
  echo "alone $(serial "$1") $3" >"$state/state"
  say "starting on one drive: $(serial "$1") ($3)"
  use "$(boot_partition "$1")" "$1"
}

split() {
  stop split "The drives $(serial "$1") and $(serial "$2") each ran without the other. A person must choose one."
}

readers=()
ask() { # a person can sit at any console, so each one has a reader
  local consoles console answer
  show "One of two drives is missing. Connect it, or type START and press Enter to start on the drive $(serial "$own") alone."
  read -ra consoles </sys/class/tty/console/active
  for console in "${consoles[@]}"; do
    while read -r answer; do
      if [ "$answer" = START ]; then
        : >"$state/allowed"
        break
      fi
    done <"/dev/$console" &
    readers+=($!)
  done
}

udevadm settle --timeout=30
loader=/sys/firmware/efi/efivars/LoaderDevicePartUUID-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f
[ -r "$loader" ] || stop loader "The loader did not say from which drive it started."
started=/dev/disk/by-partuuid/$(tail -c +5 "$loader" | tr -d '\0' | tr '[:upper:]' '[:lower:]')

# The partition that a job is making a copy of this drive; "-" when there is no job.
promised=''
told=''
begin=$(cut -d. -f1 /proc/uptime)
while :; do
  members=() own='' foreign='' expected=''
  here=''
  if [ "$promised" = - ] || [ -e "/dev/disk/by-partuuid/$promised" ]; then here=yes; fi
  mapfile -t found < <(labelled)
  for member in "${found[@]}"; do
    if [ -e "$started" ] && [ "$(disk "$member")" = "$(disk "$started")" ]; then own=$member; fi
  done
  if [ -n "$own" ]; then
    if [ -z "$promised" ]; then
      # One drive needs no mark to start, so here an unreadable one is the same as none.
      promised=$(marks "$own") || promised='- -'
      promised=${promised#* }
      continue
    fi
    system=$(tag "$own" UUID)
    for member in "${found[@]}"; do
      if [ "$(tag "$member" UUID)" = "$system" ]; then members+=("$member"); else foreign=$member; fi
    done
    expected=$(field "$own" num_devices)
  fi
  waited=$(($(cut -d. -f1 /proc/uptime) - begin))
  all=''
  if [ -n "$own" ] && [ "${#members[@]}" -ge "$expected" ]; then all=yes; fi
  if [ -n "$all" ] && [ -n "$here" ]; then break; fi
  if [ "$waited" -ge 5 ] && [ -z "$told" ]; then
    show "waiting for a drive, at most $WAIT_SECONDS seconds"
    told=yes
  fi
  if [ "$waited" -ge "$WAIT_SECONDS" ]; then
    if [ "$ALONE_WITHOUT_PERSON" = true ] || [ -n "$all" ] || [ -z "$own" ] || [ -e "$state/allowed" ]; then break; fi
    if [ "${#readers[@]}" = 0 ]; then ask; fi
  fi
  sleep 1
done
if [ "${#readers[@]}" != 0 ]; then kill "${readers[@]}" 2>/dev/null || true; fi
echo "$waited" >"$state/waited"
# The rules for a drive that has just come also tell the kernel about it. Let them end first.
udevadm settle --timeout=30

[ -n "$own" ] || stop no-system "The drive that started has no Anima OS system."
serial "$own" >"$state/loader"
[ -z "$foreign" ] || stop foreign "Another installation has the same name, on drive $(serial "$foreign"). This computer started from the drive $(serial "$own"). Remove one of them."

if [ "${#members[@]}" = 1 ]; then
  case $expected in
    1)
      echo "single $(serial "$own")" >"$state/state"
      use "$started" "$own"
      ;;
    2) start_alone "$own" "$(field "$own" generation)" missing ;;
    *) stop layout "The system expects $expected drives and 1 is here." ;;
  esac
  exit 0
fi

# In each list, the same place is the same drive.
ids=() gens=() alone=() joins=() parts=()
for member in "${members[@]}"; do
  id=$(field "$member" dev_item.devid)
  for other in "${!ids[@]}"; do
    [ "${ids[other]}" != "$id" ] ||
      stop copy "One of the drives $(serial "${members[other]}") and $(serial "$member") is a copy of the other."
  done
  both_marks=$(marks "$member") || stop unread "The boot partition of the drive $(serial "$member") cannot be read."
  ids+=("$id") gens+=("$(field "$member" generation)")
  alone+=("${both_marks% *}") joins+=("${both_marks#* }") parts+=("$(tag "$member" PARTUUID)")
  say "$(serial "$member") id $id, generation ${gens[-1]}, alone ${alone[-1]}, joins ${joins[-1]}"
done
names() { if [ "${joins[$1]}" != - ] && [ "${joins[$1]}" = "${parts[$2]}" ]; then echo yes; else echo no; fi; }

# A job is at work on these two: the one that holds the data, and the one that becomes its copy.
holder='' target=''
for one in "${!members[@]}"; do
  for two in "${!members[@]}"; do
    [ "$one" -lt "$two" ] || continue
    case $(joining "$(names "$one" "$two")" "${alone[one]}" "$(names "$two" "$one")" "${alone[two]}") in
      one) holder=$one target=$two ;;
      two) holder=$two target=$one ;;
      split) split "${members[one]}" "${members[two]}" ;;
      none) ;;
    esac
  done
done

count=${#members[@]}
if [ -n "$holder" ]; then
  job="joining $(serial "${members[holder]}") $(serial "${members[target]}")"
  used=("${members[holder]}" "${members[target]}")
  # While a drive that still works is replaced, it is here too.
  for other in "${!members[@]}"; do
    if [ "$other" = "$holder" ] || [ "$other" = "$target" ]; then continue; fi
    [ "$count" = 3 ] || stop layout "The system expects $expected drives and $count are here."
    case $(decide "${gens[holder]}" "${alone[holder]}" "${gens[other]}" "${alone[other]}") in
      both) used+=("${members[other]}") ;;
      one) forget "${members[other]}" ;;
      *) split "${members[holder]}" "${members[other]}" ;;
    esac
  done
  start_together "$job" "${used[@]}"
  exit 0
fi

[ "$expected:$count" = 2:2 ] || stop layout "The system expects $expected drives and $count are here."
case $(decide "${gens[0]}" "${alone[0]}" "${gens[1]}" "${alone[1]}") in
  both) start_together both "${members[@]}" ;;
  one)
    leave_out "${members[1]}" "${members[0]}"
    start_alone "${members[0]}" "${gens[1]}" old-copy
    ;;
  two)
    leave_out "${members[0]}" "${members[1]}"
    start_alone "${members[1]}" "${gens[0]}" old-copy
    ;;
  *) split "${members[0]}" "${members[1]}" ;;
esac
