"""Exercise Calamares through its real X11 UI on disposable, offline VM disks."""
import argparse
import json
from pathlib import Path
import secrets
import shlex
import socket
import subprocess
import time
from vm import Machine, digest, run_guest_python
from storage_checks import check_data_volume, seed_data_volume, storage_reporting
import vm_host


GUEST_MEMORY_MIB = 8192


def qmp(directory, command, arguments):
    with socket.socket(socket.AF_UNIX) as connection:
        path = directory / 'qmp.sock'
        connection.connect(str(path.readlink() if path.is_symlink() else path))
        with connection.makefile('rwb', buffering=0) as stream:
            stream.readline()
            for request in ({'execute': 'qmp_capabilities'}, {'execute': command, 'arguments': arguments}):
                stream.write((json.dumps(request)+'\n').encode())
                while True:
                    response = json.loads(stream.readline())
                    if 'error' in response:
                        raise RuntimeError(response['error'])
                    if 'return' in response:
                        break
            result = response['return']
    return result


def eject_install_media(output):
    for device in qmp(output, 'query-block', {}):
        if device.get('removable') and device.get('inserted'):
            qmp(output, 'eject', {'device': device['device'], 'force': True})


def screenshot(directory, name):
    qmp(directory, 'screendump', {'filename': str(directory / f'{name}.ppm')})


def click(machine, x, y):
    machine.command(f'DISPLAY=:0 XAUTHORITY=/home/anima/.Xauthority xdotool mousemove {x} {y} click 1')
    time.sleep(0.5)


def enter_password(machine, output, password):
    for x in (400, 600):
        click(machine, x, 300)
        for character in password:
            qmp(output, 'send-key', {'keys': [{'type': 'qcode', 'data': character}], 'hold-time': 20})
            time.sleep(0.04)


def prepare(output):
    output.mkdir(parents=True, exist_ok=False)
    vm_host.require_storage(output, 64)
    disk = output / 'installed.qcow2'
    subprocess.run(['qemu-img', 'create', '-f', 'qcow2', str(disk), '128G'], check=True)
    vm_host.copy_firmware(output)
    with (output / 'sentinel.raw').open('wb') as stream:
        stream.write(b'ANIMA_GUI_UNSELECTED_DISK')
        stream.truncate(32 * 1024**3)
    with (output / 'data.raw').open('wb') as stream:
        stream.truncate(40 * 1024**3)
    return disk


def rescan_and_cancel(machine, output):
    from console_checks import wait_label
    # The focus ring hides the right button from OCR. Anchor both controls to
    # their row and check the effects of each click separately.
    _, y, _, height = wait_label(output, 'Select the system drive')
    row = y + height // 2
    width = int(subprocess.check_output(
        ['magick', 'identify', '-format', '%w', str(output / 'current.ppm')], text=True))
    machine.command('stat -c %i /run/anima-installer-disks.json > /run/inventory-inode')
    click(machine, width - 104, row)
    machine.command("""timeout 55 sh -c 'while test "$(stat -c %i /run/anima-installer-disks.json)" = "$(cat /run/inventory-inode)"; do sleep 1; done'""", timeout=60)
    wait_label(output, 'Choose an installation disk')
    click(machine, width - 226, row)
    dialog = 'DISPLAY=:0 XAUTHORITY=/home/anima/.Xauthority xdotool search --onlyvisible --name "Reset storage"'
    machine.command(dialog)
    screenshot(output, 'storage-reset')
    qmp(output, 'send-key', {'keys': [{'type': 'qcode', 'data': 'esc'}]})
    machine.command(f'sleep 1; if {dialog}; then exit 1; fi')
    wait_label(output, 'Choose an installation disk')


def storage_controls(machine, output, baseline_digest):
    # H350. Only the verified 20261223015109 upgrade ISO has the earlier
    # storage page. A fresh install must always exercise rescan and reset.
    if baseline_digest == '2196aea1f173c9778c0b54241604eeefe61ef3bea3af0fb40af4b84f56573114':
        from console_checks import wait_label
        wait_label(output, 'Choose an installation disk')
    else:
        rescan_and_cancel(machine, output)


def graphical_install(machine, output, password, *, baseline_digest=None):
    from gui_actions import locate, tap
    machine.expect(r'root@anima-live:[^\r\n]*#', timeout=240)
    machine.send('stty -echo')
    machine.command("timeout 90 sh -c 'until DISPLAY=:0 XAUTHORITY=/home/anima/.Xauthority xdotool search --class calamares; do sleep 1; done'", timeout=100)
    time.sleep(8)
    # Empty stdin keeps this regression non-destructive even if the GUI lock is lost.
    machine.command("if anima-install </dev/null >/run/anima-cli-busy.out 2>/run/anima-cli-busy.err; then exit 1; fi; "
                    "test ! -s /run/anima-cli-busy.out; "
                    "grep -Fx 'Another installer is open. Close it before starting installation.' /run/anima-cli-busy.err")
    machine.command('busctl call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus StartServiceByName su fi.w1.wpa_supplicant1 0; busctl get-property fi.w1.wpa_supplicant1 /fi/w1/wpa_supplicant1 fi.w1.wpa_supplicant1 Interfaces')
    from battery_fixture import install as laptop_fixture
    laptop_fixture(machine)
    screenshot(output, 'welcome')
    machine.command('head -c 1048576 /dev/vda | sha256sum > /run/before-disk; head -c 1048576 /dev/vdc | sha256sum > /run/before-data')
    machine.command('nmcli connection add type ethernet con-name anima-fixture ifname fixture0; nmcli connection modify anima-fixture connection.autoconnect no')
    tap(machine, output, 'Continue')
    from console_checks import wait_label
    wait_label(output, 'No Wi-Fi adapter detected')
    screenshot(output, 'network')
    tap(machine, output, 'Continue'); screenshot(output, 'keyboard')
    tap(machine, output, 'Continue')
    for label in ('at least 12', 'Confirm password'):
        x, y, _, height = locate(output, label)
        click(machine, x+150, y+height+28)
        for character in password:
            qmp(output, 'send-key', {'keys': [{'type': 'qcode', 'data': character}], 'hold-time': 20})
            time.sleep(0.04)
    tap(machine, output, 'Continue')
    storage_controls(machine, output, baseline_digest)
    tap(machine, output, 'Choose an installation disk')
    machine.command('DISPLAY=:0 XAUTHORITY=/home/anima/.Xauthority xdotool key --delay 150 Home Down Return')
    _, y, _, height = locate(output, '40 GiB')
    click(machine, 226, y+height//2)
    screenshot(output, 'storage')
    tap(machine, output, 'Continue'); screenshot(output, 'review')
    # No authorization: clicking the destructive button must leave both disks intact.
    tap(machine, output, 'Erase selected disks')
    machine.command('head -c 1048576 /dev/vda | sha256sum | diff /run/before-disk -; head -c 1048576 /dev/vdc | sha256sum | diff /run/before-data -')
    _, y, _, height = locate(output, 'authorize erasing'); click(machine, 220, y+height//2)
    tap(machine, output, 'Back')
    _, y, _, height = locate(output, '40 GiB'); click(machine, 226, y+height//2); click(machine, 226, y+height//2)
    tap(machine, output, 'Continue'); tap(machine, output, 'Erase selected disks')
    machine.command('head -c 1048576 /dev/vda | sha256sum | diff /run/before-disk -; head -c 1048576 /dev/vdc | sha256sum | diff /run/before-data -')
    _, y, _, height = locate(output, 'authorize erasing'); click(machine, 220, y+height//2)
    tap(machine, output, 'Erase selected disks')
    time.sleep(2); screenshot(output, 'installing')
    copy_timeout = vm_host.install_copy_timeout()
    machine.command(
        f"timeout {copy_timeout} sh -c '"
        'until grep -q ANIMA_INSTALL_COMPLETE /root/.cache/calamares/session.log; do '
        'if grep -E "ANIMA_INSTALL_FAILED|Installation failed:" /root/.cache/calamares/session.log; then exit 1; fi; '
        "sleep 2; done'",
        timeout=copy_timeout + 10,
    )
    time.sleep(2); screenshot(output, 'finished')
    seed_data_volume(machine)


def require_system(machine, system):
    if system is not None:
        machine.command('test "$(readlink -f /run/current-system)" = ' + shlex.quote(system))


def application_probe(machine, name, timeout, *, arguments=()):
    tests = Path(__file__).parent
    run_guest_python(machine, (tests / name, tests / 'fixture_registry.py'), timeout,
                     arguments=arguments)


def installed_checks(machine, password, output, system=None):
    machine.expect('anima(?:-node-[a-z0-9]{4})? login:', timeout=240)
    machine.send('admin'); machine.expect('Password:'); machine.send(password)
    machine.shell('admin'); machine.send('stty -echo')
    require_system(machine, system)
    machine.command("findmnt -n -o OPTIONS / | tr ',' '\\n' | grep -qx ro; test -w /home/admin; ! touch /host-write-test")
    machine.command('command -v lspci; command -v nmcli; systemctl is-active NetworkManager; systemctl show -p Result --value anima-keymap | grep -qx success; systemctl show -p ExecMainStartTimestampMonotonic --value anima-keymap | grep -qv "^0$"; test -s /persist/console.map')
    machine.command('nmcli -g NAME connection show | grep -qx anima-fixture')
    machine.command("podman info --format '{{.Host.Security.Rootless}}' | grep -qx true", timeout=60)
    from battery_fixture import install as laptop_fixture
    machine.send('sudo -i'); machine.expect('password for admin:'); machine.send(password)
    machine.shell('root')
    check_data_volume(machine)
    laptop_fixture(machine, installed=True)
    from container_checks import installed_docker
    installed_docker(machine)
    from build_checks import installed_build
    installed_build(machine)
    from build_lease_checks import installed_build_leases
    installed_build_leases(machine)
    from workspace_probe import installed_workspaces
    installed_workspaces(machine)
    machine.send('exit'); machine.shell('admin')
    from console_checks import installed_console, installed_wifi
    installed_wifi(machine, password)
    filesystem_bytes = installed_console(machine, output, password, with_data_volume=True)
    machine.send('sudo -s'); machine.expect('password for admin:'); machine.send(password)
    machine.shell('root')
    storage_reporting(machine, output)
    from container_checks import enable_installed_hosting
    enable_installed_hosting(machine)
    application_probe(machine, 'cutover_probe.py', 420, arguments=('migrate',))
    machine.command('sudo test -r /persist/owner-password; sudo find /persist/network-connections -name "*.nmconnection" -printf "%m\\n" | grep -qx 600')
    machine.command("grep -Ex 'anima-node-[a-f0-9]{4}' /etc/hostname; cmp /etc/hostname /persist/hostname; cp /etc/hostname /home/admin/hostname-before; cmp /etc/hostname /proc/sys/kernel/hostname")
    machine.command('echo retained > /home/admin/gui-sentinel; cp /etc/machine-id /home/admin/machine-id-before; chown admin:users /home/admin/gui-sentinel /home/admin/machine-id-before')
    machine.send('sudo systemctl reboot')
    machine.expect('anima(?:-node-[a-z0-9]{4})? login:', timeout=240)
    machine.send('admin'); machine.expect('Password:'); machine.send(password)
    machine.shell('admin'); machine.send('stty -echo')
    require_system(machine, system)
    machine.command('cmp ~/hostname-before /etc/hostname; cmp ~/hostname-before /proc/sys/kernel/hostname; grep -qx retained ~/gui-sentinel; cmp /etc/machine-id ~/machine-id-before; nmcli -g NAME connection show | grep -qx anima-fixture')
    machine.command('test ! -r /persist/data-volumes.json')
    machine.send('sudo -i'); machine.expect('password for admin:'); machine.send(password)
    machine.shell('root')
    check_data_volume(machine)
    application_probe(machine, 'cutover_probe.py', 150, arguments=('verify-restart',))
    machine.send('exit'); machine.shell('admin')
    return filesystem_bytes


def run(iso, output, power="shutdown", remote_tools=None, *, expected_system=None):
    disk = prepare(output)
    if remote_tools is not None:
        from remote_checks import TOOL_FILES
        import update_fixture
        remote_disk = update_fixture.prepare(remote_tools, output, TOOL_FILES)
    before = digest(output / 'sentinel.raw')
    password = secrets.token_hex(12)
    results = []
    installed_system = None
    machine = Machine(output, disk, boot_iso=iso, memory_mib=GUEST_MEMORY_MIB)
    try:
        graphical_install(machine, output, password)
        results.append({'case': 'graphical-multidrive-install-and-authorization-reset', 'result': 'Passed'})
        from gui_actions import locate, tap
        locate(output, 'Installation complete')
        try:
            locate(output, 'Continue')
        except ValueError:
            pass
        else:
            raise AssertionError('Continue must not appear after installation')
        if power == 'shutdown':
            tap(machine, output, 'Shut down'); machine.wait_exit(); machine.close()
            machine = Machine(output, disk, memory_mib=GUEST_MEMORY_MIB)
        else:
            tap(machine, output, 'Restart')
            machine.expect('reboot: Restarting system', timeout=90)
            eject_install_media(output)
        results.append({'case': 'completion-'+power, 'result': 'Passed'})
        filesystem_bytes = installed_checks(machine, password, output, expected_system)
        if expected_system is not None:
            installed_system = expected_system
            results.append({'case': 'installed-candidate-generation', 'result': 'Passed'})
        results.append({'case': 'installed-recorded-data-volume', 'result': 'Passed',
                        'initial_boot': 'cold' if power == 'shutdown' else 'restart'})
        results.append({'case': 'installed-storage-capacity', 'result': 'Passed',
                        'screenshot': 'console-storage-capacity.ppm',
                        'filesystem_bytes': filesystem_bytes})
        results.append({'case': 'installed-podman-to-docker-cutover-and-reboot', 'result': 'Passed',
                        'limitation': 'Rootful named volume; synthetic Hosting socket request'})
        results.append({'case': 'installed-workspace-runner-and-loopback-previews', 'result': 'Passed',
                        'limitation': 'Offline node brokers only; no real provider login, Hub relay or client'})
        results.append({'case': 'installed-workspace-storage-accounting', 'result': 'Passed'})
        results.append({'case': 'installed-hosting-pressure-outage-and-recovery', 'result': 'Passed',
                        'limitation': 'Controller outage with sampled HTTP responses in the offline guest'})
        screenshot(output, 'installed-console')
        results.append({'case': 'installed-gui-auth-lock-network-display-readonly-persistence', 'result': 'Passed'})
        from update_test import root
        root(machine, password)
        application_probe(machine, 'application_terminal_probe.py', 300)
        results.append({'case': 'installed-hosting-and-application-terminal', 'result': 'Passed'})
        if remote_tools is not None:
            from remote_checks import check
            update_fixture.attach(machine, output, remote_disk, serve_https=False)
            check(machine, password, remote_tools)
            results.append({'case': 'installed-private-ssh-rdp-vnc', 'result': 'Passed',
                            'limitation': 'Synthetic private-link peers'})
    except Exception as error:
        results.append({'case': 'gui-run', 'result': 'Failed', 'reason': str(error)})
        screenshot(output, 'failure')
    finally:
        machine.close()
        after = digest(output / 'sentinel.raw')
        results.append({'case': 'unselected-disk', 'result': 'Passed' if before == after else 'Failed'})
        (output / 'results.json').write_text(json.dumps({
            'iso_sha256': digest(iso), 'installed_system': installed_system, 'results': results,
        }, indent=2)+'\n')
    if any(result['result'] != 'Passed' for result in results):
        raise SystemExit(1)


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('iso', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('--power', choices=['shutdown','restart'], default='shutdown')
    parser.add_argument('--private-access-tools', type=Path)
    parser.add_argument('--expected-system')
    args = parser.parse_args()
    run(args.iso.resolve(), args.output.resolve(), args.power,
        args.private_access_tools.resolve() if args.private_access_tools else None,
        expected_system=args.expected_system)
