"""Unattended Anima OS activation on disposable real-EFI VMs (OS5-A2, AOS-046, AOS-026, AOS-027).

The same fixture as update_boot_test.py: real kernels, systemd-boot with boot counting and a
persistent ESP. Three signed releases carry the same candidate system: the test breaks the boot
entry of the first, so it fails its gate, the feed withdraws the second after it is staged, and
the third is good. Each key, identity and work
record is synthetic. Nothing here touches a host disk, the network or a production device.
"""
import argparse
import base64
from datetime import datetime, timedelta, timezone
import json
from pathlib import Path
import shutil
import subprocess
import time

from gui_test import qmp
import update_fixture
from update_boot_test import FALLBACK, ready
from vm import Machine, digest, prepare

FEED = '/run/update-origin/os/preview/x86_64-linux'
STATE = '/persist/anima-updates/state.json'
ATTEMPT = '/persist/anima-updates/unattended-attempt.json'
OWNER = '/persist/anima-updates/unattended.json'
LOCK_ID = '0192f6b0-7c1e-7a3b-9d2f-4e5a6b7c8d9e'
CERT = 'Environment=SSL_CERT_FILE=/run/update-origin/certificate.pem'


def version(hours_ago):
    return (datetime.now(timezone.utc) - timedelta(hours=hours_ago)).strftime('%Y%m%d%H%M%S')


def envelope(payload, key, path):
    """Sign `payload` with `key` as the publisher does and write its envelope to `path`."""
    data = path.with_suffix('.payload')
    data.write_text(json.dumps(payload, sort_keys=True))
    signature = subprocess.check_output(['openssl', 'dgst', '-sha256', '-sign', str(key), str(data)])
    path.write_text(json.dumps({'payload': base64.b64encode(data.read_bytes()).decode(),
                                'signature': base64.b64encode(signature).decode()}) + '\n')


def releases(candidate, key, output):
    """Release 1 from package.py; releases 2 and 3 are the same archive under newer versions. The
    format 2 feeds that the device reads (AOS-027): each later one is issued later."""
    first, second, third = version(3), version(2), version(1)
    package = output / 'package'
    subprocess.run(['python3', str(Path(__file__).resolve().parents[2] / 'updates/package.py'),
                    candidate, str(package), '--key', str(key), '--version', first], check=True)
    listing = json.loads(base64.b64decode(json.loads((package / 'feed-2.json').read_text())['payload']))
    for later in (second, third):
        (package / later).mkdir()
        shutil.copy(package / first / 'system.nar.xz', package / later / 'system.nar.xz')

    def offering(target, issued, withdrawn=()):
        entry = dict(listing['target'], version=target, url=listing['target']['url'].replace(first, target))
        return dict(listing, target=entry, issuedAt=listing['issuedAt'] + issued, withdrawn=list(withdrawn))

    envelope(offering(second, 1), key, package / 'feed-2-second.json')
    envelope(offering(third, 2, [second]), key, package / 'feed-2-withdrawn.json')
    # A feed with one changed byte of its payload, and a feed signed by a key that no device trusts.
    corrupt = json.loads((package / 'feed-2-second.json').read_text())
    payload = bytearray(base64.b64decode(corrupt['payload']))
    payload[len(payload) // 2] ^= 1
    corrupt['payload'] = base64.b64encode(bytes(payload)).decode()
    (package / 'feed-2-corrupt.json').write_text(json.dumps(corrupt) + '\n')
    stranger = output / 'stranger.pem'
    subprocess.run(['openssl', 'genpkey', '-algorithm', 'RSA', '-pkeyopt', 'rsa_keygen_bits:2048',
                    '-out', str(stranger)], check=True, capture_output=True)
    envelope(offering(second, 1), stranger, package / 'feed-2-unsigned.json')
    return package, first, second, third


def offer(machine, name):
    """Serve the format 2 feed `name` of the fixture origin in place of feed-2.json."""
    machine.command(f'umount {FEED}/feed-2.json 2>/dev/null || true; mount --bind {FEED}/{name} {FEED}/feed-2.json')


def hold(machine):
    """Hold a restart lock in a unit of its own, as a job of the daemon does (AOS-046)."""
    machine.command(
        "systemd-run --unit=test-job --collect sh -c 'cd /run/anima-restart-locks; "
        f"exec 9>.{LOCK_ID}.pending; flock -x 9; printf %s \\'{{\"schema\":1,\"job\":\"test job\"}}\\' >&9; "
        f"mv .{LOCK_ID}.pending {LOCK_ID}.lock; exec sleep infinity'")
    machine.command(f'timeout 10 sh -c "until test -e /run/anima-restart-locks/{LOCK_ID}.lock; do sleep 0.2; done"')


def services(machine):
    """After each boot: serve the origin and let the timers' units trust its certificate."""
    update_fixture.serve(machine)
    for unit in ('anima-update-check', 'anima-update-unattended'):
        machine.command(f"mkdir -p /run/systemd/system/{unit}.service.d; "
                        f"printf '[Service]\\n{CERT}\\n' > /run/systemd/system/{unit}.service.d/test.conf")
    machine.command('systemctl daemon-reload')


def owner(machine, window_start, minutes):
    choice = json.dumps({'schema': 1, 'enabled': True, 'window': {'start': window_start, 'minutes': minutes}})
    machine.command(f"umask 077; printf '%s' '{choice}' > {OWNER}")


def attempt(machine, phase, extra='true'):
    """Run the unit that the timer runs, then check its kept outcome."""
    machine.command('systemctl start anima-update-unattended.service', timeout=300)
    machine.command(f"jq -e '.phase == \"{phase}\" and ({extra})' {ATTEMPT}")


def run(fixture, output):
    disk, sentinel = prepare((fixture / 'anima.qcow2').resolve(), output)
    candidate = (fixture / 'system-b').read_text().strip()
    previous = (fixture / 'system-a').read_text().strip()
    package, first, second, third = releases(candidate, fixture / 'keys/private.pem', output)
    update_fixture.prepare(package, output)
    machine = Machine(output, disk)
    results = []
    started = time.monotonic()

    def passed(case):
        results.append({'case': case, 'result': 'Passed', 'seconds': round(time.monotonic() - started)})

    try:
        ready(machine, 'A')
        machine.command('sha256sum /persist/identity/sentinel /persist/workload/sentinel > /persist/retained.sha256')
        machine.command('cat /etc/machine-id > /persist/identity-before')
        closed = (datetime.now(timezone.utc) + timedelta(hours=6)).strftime('%H:%M')
        owner(machine, closed, 60)
        services(machine)
        machine.command('systemctl start anima-update-check.service', timeout=900)
        machine.command(f"jq -e '.phase == \"staged\" and .version == \"{first}\"' {STATE}")
        machine.command('cp /boot/loader/loader.conf /run/loader-before')
        attempt(machine, 'waiting-for-window')
        machine.command('cmp /boot/loader/loader.conf /run/loader-before')
        passed('outside-the-window-no-restart')

        # Each hold is in place before the window opens, so the timer can only defer.
        hold(machine)
        owner(machine, '00:00', 1440)
        attempt(machine, 'waiting', '.waitingOn == ["test job"]')
        machine.command('cmp /boot/loader/loader.conf /run/loader-before; test ! -e /run/anima-os/maintenance.json')
        machine.command("jq -e '.waitingOn == [\"test job\"] and (.phases | map(.phase) | index(\"waiting\") != null)' "
                        "/persist/anima-admission/restart-drain.json")
        passed('a-restart-lock-holds-the-restart-and-names-its-job')

        python = "$(nix-store -qR /run/current-system | grep -E '/[^/]+-python3-[0-9.]+$' | head -n1)/bin/python3"
        session = ("import socket,time; s=socket.socket(); s.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1); "
                   "s.bind((\\\"127.0.0.1\\\",5900)); s.listen(); c=socket.create_connection((\\\"127.0.0.1\\\",5900)); "
                   "a,_=s.accept(); time.sleep(86400)")
        machine.command(f'systemd-run --unit=test-session --collect {python} -c "{session}"')
        machine.command("timeout 10 sh -c 'until ss -tn state established | grep -q 127.0.0.1:5900; do sleep 0.2; done'")
        machine.command('systemctl stop test-job.service')
        attempt(machine, 'waiting', '.waitingOn == ["remote session on port 5900"]')
        machine.command('cmp /boot/loader/loader.conf /run/loader-before')
        passed('a-live-session-holds-the-restart')

        # Release 1 fails its gate: its entry masks a service that the gate requires.
        machine.command("sed -i '/^options /s/$/ systemd.mask=display-manager.service/' "
                        "/boot/loader/entries/anima-candidate+2.conf; sync")
        machine.command('systemctl stop test-session.service')
        # No command from here: the timer activates the release by itself.
        machine.expect('reboot: Restarting system', timeout=420)
        machine.expect('Linux version', timeout=120)
        time.sleep(60)
        qmp(output, 'system_reset', {})  # A power loss while the gate tries its checks again.
        ready(machine, 'A', FALLBACK)
        services(machine)
        machine.command(f'test "$(readlink -f /run/current-system)" = {previous}')
        machine.command(f"jq -e '.phase == \"rolled-back\"' {STATE}")
        machine.command(f"jq -e '.versions == [\"{first}\"]' /persist/anima-updates/quarantine.json")
        machine.command('test -f /boot/loader/entries/anima-candidate+0-2.conf; sha256sum -c /persist/retained.sha256')
        passed('a-failed-gate-falls-back-by-itself-also-after-a-power-loss-in-the-gate')

        machine.command("SSL_CERT_FILE=/run/update-origin/certificate.pem anima-os-update automatic | "
                        f"jq -e '.ok and .value.phase == \"held\" and .value.version == \"{first}\"'", timeout=300)
        attempt(machine, 'nothing-staged')
        machine.command(f'test "$(readlink -f /run/current-system)" = {previous}')
        passed('the-quarantined-release-is-not-tried-again')

        # Check 5: the lock keeps the timer from a restart while the feed is broken.
        hold(machine)
        offer(machine, 'feed-2-second.json')
        machine.command('systemctl start anima-update-check.service', timeout=900)
        machine.command(f"jq -e '.phase == \"staged\" and .version == \"{second}\"' {STATE}")
        for broken in ('feed-2-corrupt.json', 'feed-2-unsigned.json'):
            offer(machine, broken)
            attempt(machine, 'deferred', '.reason | test("signature|envelope|invalid")')
            machine.command(f"jq -e '.phase == \"staged\"' {STATE}; test -f /boot/loader/entries/anima-candidate+2.conf")
        passed('a-corrupted-feed-and-an-unsigned-feed-are-refused-before-a-restart')
        offer(machine, 'feed-2-withdrawn.json')
        attempt(machine, 'withdrawn', f'.version == "{second}"')
        machine.command(f"jq -e '.phase == \"withdrawn\" and .version == \"{second}\"' {STATE}")
        machine.command('! ls /boot/loader/entries/anima-candidate*.conf 2>/dev/null; grep -qx "default anima-current.conf" /boot/loader/loader.conf')
        passed('a-withdrawn-staged-release-is-removed-and-never-activated')
        machine.command('systemctl start anima-update-check.service', timeout=900)
        machine.command(f"jq -e '.phase == \"staged\" and .version == \"{third}\"' {STATE}")
        machine.command("systemd-run --unit=test-power-cut --collect sh -c "
                        "'until grep -q \"anima-\\*\" /boot/loader/loader.conf; do sleep 0.02; done; "
                        "echo ANIMA_LOADER_SWITCHED > /dev/ttyS0'")
        # No command: the timer activates release 3; the power fails as the boot switch is made.
        machine.command('systemctl stop test-job.service')
        machine.expect('ANIMA_LOADER_SWITCHED', timeout=420)
        qmp(output, 'system_reset', {})
        ready_after_cut(machine)
        machine.command(f'test "$(readlink -f /run/current-system)" = {candidate}')
        machine.command(f"jq -e '.phase == \"current\" and .version == \"{third}\"' {STATE}")
        machine.command("findmnt -n -o OPTIONS / | tr ',' '\\n' | grep -qx ro")
        machine.command('sha256sum -c /persist/retained.sha256; cmp /persist/identity-before /etc/machine-id')
        machine.command("jq -e '.phases | map(.phase) | index(\"restarted\") != null' /persist/anima-admission/restart-drain.json")
        passed('a-good-release-activates-with-no-person-also-after-a-power-loss-in-the-switch')
        machine.send('systemctl poweroff')
        machine.wait_exit()
    except Exception as error:
        results.append({'case': 'unattended-acceptance', 'result': 'Failed', 'reason': str(error)})
        raise
    finally:
        machine.close()
        after = digest(output / 'sentinel.raw')
        results.append({'case': 'unselected-disk-unchanged', 'result': 'Passed' if after == sentinel else 'Failed'})
        (output / 'unattended-results.json').write_text(json.dumps({
            'seconds': round(time.monotonic() - started), 'candidate': candidate, 'previous': previous,
            'releases': [first, second, third], 'results': results}, indent=2) + '\n')
    if any(result['result'] != 'Passed' for result in results):
        raise RuntimeError('Unattended acceptance failed; see unattended-results.json')


def ready_after_cut(machine):
    """The cut leaves either the previous system (the switch was lost: the update stays staged
    once, and the timer activates it again) or the candidate. Both must end on the candidate."""
    match = machine.expect('ANIMA_UPDATE_READY_(A|B)', timeout=900)
    if match.group(1) == 'A':
        machine.expect(r'root@anima:[^\r\n]*#')
        machine.send('export PS1="ANIMA_PROMPT> "; stty -echo')
        machine.expect('ANIMA_PROMPT> ')
        services(machine)
        machine.command(f"jq -e '.phase == \"staged\" and .interrupted == 1' {STATE}")
        ready(machine, 'B', 900)
    else:
        machine.expect(r'root@anima:[^\r\n]*#')
        machine.send('export PS1="ANIMA_PROMPT> "; stty -echo')
        machine.expect('ANIMA_PROMPT> ')


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('fixture', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    run(args.fixture.resolve(), args.output.absolute())
