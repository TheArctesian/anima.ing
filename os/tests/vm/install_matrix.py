"""Install a frozen, unsigned ISO on one disposable storage layout and boot it offline."""
import argparse
from contextlib import closing
from dataclasses import dataclass
import json
from pathlib import Path
import secrets
import sys

from gui_test import require_system
from installer_checks import install_request, install_selected, prepare_serial_disk
import storage_fixtures
from update_test import login
from vm import Machine, digest
import vm_host

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'release'))
from qualification import checked_candidate, frozen_harness, vm_system


def select_linked(machine):
    """Reject the system disk alone before confirming all three AlmaLinux members."""
    machine.command("""
        for d in /dev/vda /dev/vdc /dev/vdd; do head -c 4194304 "$d" | sha256sum; done >/run/before
        if anima-install </run/install.json >/run/refusal; then exit 1; fi
        jq -e 'select(.state == "failed" and (.error | contains("Linked drives")))' /run/refusal
        for d in /dev/vda /dev/vdc /dev/vdd; do head -c 4194304 "$d" | sha256sum; done | diff /run/before -
        anima-os-install inventory >/run/disks.json
        jq -e --slurpfile disks /run/disks.json '
          .data = [$disks[0][] | select(.eligible and (.path == "/dev/vdc" or .path == "/dev/vdd"))]
          | select(.data | length == 2)
          | .confirmed = [(.selected, .data[]) | {path, "maj:min", size, model, serial}]
        ' /run/install.json >/run/multi.json
        mv /run/multi.json /run/install.json
    """, timeout=90)


@dataclass(frozen=True)
class Trial:
    output: Path
    image: Path
    case: str


def install(trial, iso, first, password):
    case = trial.case
    # Reset boot order before returning to the ISO after a previous installation.
    if not first:
        vm_host.copy_firmware(trial.output)
    with closing(Machine(trial.output, trial.image, boot_iso=iso, memory_mib=6144)) as machine:
        machine.expect(r'root@anima-live:[^\r\n]*#', timeout=240)
        machine.send('stty -echo')
        machine.command('systemctl stop display-manager; pkill -TERM -x calamares || true; sleep 1')
        if first:
            storage_fixtures.seed(machine, case)
        install_request(machine, password)
        if case == 'almalinux':
            select_linked(machine)
        if case == 'interrupted' and first:
            machine.send('anima-install </run/install.json')
            machine.expect('Installing verified local system closure', timeout=240)
            # Drop power while copying. No shutdown command, no reused approval.
            return
        if not first:
            machine.command("jq -e '.selected.anima_labels' /run/install.json")
            if case == 'interrupted':
                machine.command("jq -e '.selected | .release and (.reason | contains(\"interrupted\"))' /run/install.json")
                machine.command('lsblk -ndo PARTLABEL /dev/vda1 | grep -qx ANIMA_SETUP')
        install_selected(machine)
        machine.command('lsblk -ndo PARTLABEL /dev/vda1 | grep -qx ESP; '
                        'blkid -s LABEL -o value /dev/vda2 | grep -qx ANIMA_OS')
        machine.send('systemctl poweroff')
        machine.wait_exit()


def first_boot(trial, expected, password, first):
    case = trial.case
    with closing(Machine(trial.output, trial.image, memory_mib=6144)) as machine:
        login(machine, password)
        require_system(machine, expected)
        machine.command("findmnt -n -o OPTIONS / | tr ',' '\\n' | grep -qx ro; test -s /persist/console.map")
        if case == 'reinstall':
            if first:
                machine.command('touch /persist/previous-install; sync')
            else:
                machine.command('test ! -e /persist/previous-install')
        if case == 'almalinux':
            machine.command("""
                timeout 45 sh -c 'until systemctl is-active --quiet anima-data-volumes.service; do sleep 1; done'
                jq -e 'length == 2' /persist/data-volumes.json
                for d in /dev/vdc1 /dev/vdd1; do
                    uuid=$(blkid -s UUID -o value "$d")
                    test -n "$uuid"
                    test "$(findmnt -nr -o UUID --mountpoint "/persist/volumes/$uuid")" = "$uuid"
                done
            """, timeout=55)
        machine.send('systemctl poweroff')
        machine.wait_exit(timeout=240)


def run(folder, output, case):
    frozen_harness()
    receipt = checked_candidate(folder, unsigned=True, test_tools=True)
    expected = vm_system(receipt)
    iso = folder / 'anima-os-x86_64.iso'
    image = prepare_serial_disk(iso, output)
    trial = Trial(output, image, case)
    storage_fixtures.prepare(output, case)
    sentinel = output / 'sentinel.raw'
    before = digest(sentinel)
    results = []
    report = {'iso_sha256': receipt['isoSha256'], 'source_revision': receipt['sourceRevision'],
              'layout': case, 'results': results}
    attempts = 2 if case in ('interrupted', 'reinstall') else 1
    for attempt in range(1, attempts + 1):
        password = secrets.token_hex(12)
        phase = f'install-{attempt}'
        try:
            install(trial, iso, attempt == 1, password)
            if case == 'interrupted' and attempt == 1:
                results.append({'case': 'power-loss-during-install', 'result': 'Passed'})
                continue
            results.append({'case': phase, 'result': 'Passed'})
            phase = f'first-boot-{attempt}'
            first_boot(trial, expected, password, attempt == 1)
            results.append({'case': phase, 'result': 'Passed'})
            report['installed_system'] = expected
        except Exception as error:
            results.append({'case': phase, 'result': 'Failed',
                            'reason': str(error).replace(password, '[fixture password]')})
            break
    after = digest(sentinel)
    results.append({'case': 'unselected-disk', 'result': 'Passed' if before == after else 'Failed',
                    'before': before, 'after': after})
    (output / 'results.json').write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps(report, indent=2))
    if any(row['result'] != 'Passed' for row in results):
        raise SystemExit(1)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('folder', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('case', choices=storage_fixtures.CASES)
    args = parser.parse_args()
    run(args.folder.resolve(), args.output.absolute(), args.case)
