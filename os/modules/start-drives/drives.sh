# What choose.sh reads from a drive, and the one mark that it writes.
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

# Whether the target of a replace has one of its drives here, among the members in choose.sh.
target_partnered() {
  local place target='' others=()
  for place in "${!members[@]}"; do
    if [ "${ids[place]}" = 0 ]; then
      target=$(field "${members[place]}" generation)
    else
      others+=("$(field "${members[place]}" generation)")
    fi
  done
  partnered "${target:-0}" "${others[@]}"
}
