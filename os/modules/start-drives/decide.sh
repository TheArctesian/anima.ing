# Which of two drives may start the system. No I/O, so it can be tested alone.
#
# generation: the number of the last write in the Btrfs superblock.
# alone:      the generation at which this drive first started without the other one, or "-".
# names:      "yes" when the mark anima-joining on this drive names the other one, else "no".

# Whether a job is making one drive a copy of the other one. Prints the drive that holds the data,
# one of:  one | two | split | none
# A mark of the job counts on either drive: near its end the computer can start from the new copy.
joining() { # names_one alone_one names_two alone_two
  case $1:$3 in
    yes:no) if [ "$4" = - ]; then echo one; else echo split; fi ;;
    no:yes) if [ "$2" = - ]; then echo two; else echo split; fi ;;
    yes:yes) echo split ;;
    *) echo none ;;
  esac
}

# Prints one of:  both | one | two | split
decide() { # generation_one alone_one generation_two alone_two
  local gen_one=$1 alone_one=$2 gen_two=$3 alone_two=$4
  if [ "$alone_one" != - ] && [ "$alone_two" != - ]; then
    echo split
  elif [ "$alone_one" != - ]; then
    # The other drive must not hold a write from after the moment they parted.
    if [ "$gen_two" -gt $((alone_one + 1)) ]; then echo split; else echo one; fi
  elif [ "$alone_two" != - ]; then
    if [ "$gen_one" -gt $((alone_two + 1)) ]; then echo split; else echo two; fi
  # Btrfs ends a write on both drives before it begins the next, so a power cut leaves a
  # difference of 1 at most. More means that one drive was gone while the system ran.
  elif [ $((gen_one - gen_two)) -gt 1 ]; then
    echo one
  elif [ $((gen_two - gen_one)) -gt 1 ]; then
    echo two
  else
    echo both
  fi
}

# Two drives have the same number in the filesystem. After a repair onto a third drive, the old one
# is behind and never ran alone. Two that are level are one drive and a copy of it.
# Prints one of:  one | two | split | copy
same_place() { # expected_drives generation_one alone_one generation_two alone_two
  local newer=one behind=$(($2 - $4)) alone_old=$5
  if [ "$behind" -lt 0 ]; then newer=two behind=$((-behind)) alone_old=$3; fi
  if [ "$1" != 2 ] || [ "$behind" -le 1 ]; then
    echo copy
  elif [ "$alone_old" != - ]; then
    echo split
  else
    echo "$newer"
  fi
}

# How many of its places a filesystem has filled, from the numbers of the drives that are here.
# A drive and its old copy fill one. The target of a replace has the number 0 and fills its own.
places() {
  local seen=' ' count=0 id
  for id; do
    case $seen in *" $id "*) continue ;; esac
    seen+="$id " count=$((count + 1))
  done
  echo "$count"
}

# The target of a replace is written together with the drives that are in use. A drive that is
# behind it is an old copy, and the one that fills it is not here.
partnered() { # generation_target, then the generation of each other drive
  local target=$1 generation
  shift
  for generation; do
    if [ "$((generation + 1))" -ge "$target" ]; then
      echo yes
      return
    fi
  done
  echo no
}

# The loader did not say from which drive it started. Only one answer is safe, and only when no
# other system came for a while: a slow drive can hold the one that the computer started.
# Prints one of:  use | wait | stop
without_loader() { # labelled_drives expected_drives seconds_as_the_only_one
  if [ "$1:$2" != 1:1 ]; then
    echo stop
  elif [ "$3" -lt 10 ]; then
    echo wait
  else
    echo use
  fi
}
