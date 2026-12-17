#!/bin/bash
# First boot only. The overlay and its private key die with this VM.
set -euo pipefail
trap 'poweroff' EXIT
export DEBIAN_FRONTEND=noninteractive
channel=/dev/virtio-ports/ing.anima.runner
exec 3<>"$channel"
echo preparing >&3
apt-get -o Acquire::Retries=3 update -q
apt-get install -yq --no-install-recommends ca-certificates git curl jq unzip zip xz-utils zstd \
  build-essential docker.io docker-buildx libicu70 libkrb5-3 libssl3 libunwind8 liblttng-ust1 fuse3
systemctl enable --now docker
docker info >/dev/null
docker buildx version
useradd -m -s /bin/bash -G docker runner
echo 'runner ALL=(ALL) NOPASSWD: ALL' >/etc/sudoers.d/runner
chmod 0440 /etc/sudoers.d/runner
install -d -o runner -g runner /home/runner/actions
cd /home/runner/actions
curl -fsSL --retry 3 https://github.com/actions/runner/releases/download/v2.339.1/actions-runner-linux-x64-2.339.1.tar.gz -o agent.tar.gz
echo '54f810059f43463d2caf9d57fec2fc04fab8f57fd207c6d77be57ff7f07ba11f  agent.tar.gz' | sha256sum -c -
runuser -u runner -- tar -xzf agent.tar.gz
rm agent.tar.gz
runuser -u runner -- bash -ec '
  curl -fsSL --retry 3 https://sh.rustup.rs -o /home/runner/rustup.sh
  sh /home/runner/rustup.sh -y --profile minimal --default-toolchain none
  test -x "$HOME/.cargo/bin/rustup"
  ./bin/Runner.Listener --version
'
umask 077
openssl req -x509 -newkey rsa:3072 -nodes -days 1 -subj /CN=anima-job -keyout /run/job.key -out /run/job.crt 2>/dev/null
base64 -w0 /run/job.crt >&3
echo >&3
IFS= read -r envelope <&3
echo "$envelope" | base64 -d | openssl cms -decrypt -binary -inform DER -recip /run/job.crt -inkey /run/job.key >/run/job.input
exec 4</run/job.input
rm /run/job.key /run/job.input
exec 3>&-
# The runner uses the same temporary VM for its work folder and all job tools.
install -d -o runner -g runner /opt/hostedtoolcache
export RUNNER_TOOL_CACHE=/opt/hostedtoolcache AGENT_TOOLSDIRECTORY=/opt/hostedtoolcache
runuser -u runner -- bash -ec '
  export PATH="$HOME/.cargo/bin:$PATH"
  IFS= read -r config
  exec ./run.sh --jitconfig "$config"
' <&4
