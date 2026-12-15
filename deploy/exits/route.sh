set -eu
umask 077
export PATH=/usr/sbin:/usr/bin:/sbin:/bin
cd /
work=$(mktemp -d /tmp/anima-exit.XXXXXXXX)
pid=
cleanup() {
    if [ -n "$pid" ]; then
        for attempt in 1 2 3 4 5; do
            kill "$pid" 2>/dev/null || break
            sleep 1
        done
        wait "$pid" || :
    fi
    rm -rf "$work"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
cd "$work"
case "$(uname -s)-$(uname -m)" in
    Darwin-arm64) target=darwin-arm64; digest=eabde74438348b7e4566515eb76a7b575578fd38578189ecbd98586e50c462b5 ;;
    Darwin-x86_64) target=darwin-amd64; digest=fd04b6a862e146e63d0669d2f94d390e128023a6a0290f25a16f243457d1a4c6 ;;
    Linux-x86_64) target=linux-amd64; digest=24cadd90f6907ea0c5786a7dd61a3bfc1aa6b6fd0c4455fcf8737b57f6018f33 ;;
    Linux-aarch64) target=linux-arm64; digest=4b5430e10694163a03abe0781213a4e1d9120394c21b65edcd6337d1b3a0d505 ;;
    *) exit 1 ;;
esac
bundle=sing-box-1.14.9-$target
kill -0 "$proxy"
curl -qfsSL --max-time 45 "https://github.com/SagerNet/sing-box/releases/download/v1.14.9/$bundle.tar.gz" -o package
case "$target" in
    darwin*) echo "$digest  package" | shasum -a 256 -c - ;;
    linux*) echo "$digest  package" | sha256sum -c - ;;
esac
tar -xzf package "$bundle/sing-box"
cat >tun.json <<'PROFILE'
@PROFILE@
PROFILE
"$bundle/sing-box" check -c tun.json
kill -0 "$proxy"
"$bundle/sing-box" run -c tun.json &
pid=$!
while kill -0 "$proxy" && kill -0 "$pid"; do sleep 1; done
trap - EXIT
cleanup
