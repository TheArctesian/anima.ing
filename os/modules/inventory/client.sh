[[ $# == 1 ]] || exit 64
case "$1" in
  containers|storage|networks|updates) ;;
  *) exit 64 ;;
esac
# EOF by itself can mean a crashed or timed-out reader. Only the last
# record can establish success, including for a genuinely empty list.
socat -u "UNIX-CONNECT:/run/anima-inventory-$1.sock" STDOUT |
  awk 'done { invalid = 1; exit }
       $0 == "ANIMA_INVENTORY_COMPLETE" { done = 1; next }
       { print }
       END { if (!done || invalid) exit 1 }'
