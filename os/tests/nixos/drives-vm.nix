# The drive readings on a guest with a SATA, an NVMe and a virtual drive. The units run with their
# real confinement, so a missing permission shows as a drive that cannot be read.
{ pkgs, workspaceRoot }:
let
  drives = import ../../modules/drives.nix { inherit pkgs workspaceRoot; };
  storage = import ../../packages/storage-package.nix { inherit pkgs workspaceRoot; };
  blank = pkgs.runCommand "blank-drive" {} "truncate -s 2G $out";
  drive = id: "-drive if=none,id=${id},file=${blank},format=raw,snapshot=on";
  scenario = pkgs.writeText "drives-check.py" ''
    import json, pathlib, subprocess
    def command(*args):
        return subprocess.check_output(args, text=True).strip()
    def reading(kind):
        command('systemctl', 'start', f'anima-drive-{kind}.service')
        name = 'health' if kind == 'health' else 'usage'
        kept = pathlib.Path(f'/persist/anima-drives/{name}.json')
        assert kept.stat().st_mode & 0o777 == 0o600
        shown = command('anima-os-storage', 'drives' if kind == 'health' else 'usage', '--saved')
        assert json.loads(shown) == json.loads(kept.read_text())
        return json.loads(shown)
    def by_serial(report):
        return {drive['serial']: drive for drive in report['drives']}

    system = next(disk['path'] for disk in json.loads(command('lsblk', '--json', '--paths', '-o', 'PATH,SERIAL'))['blockdevices'] if disk['serial'] == 'SATA-SECRET')
    command('mkfs.btrfs', '-f', system)
    pathlib.Path('/mnt/top').mkdir(parents=True)
    command('mount', system, '/mnt/top')
    for name in ('@persist', '@nix', '@var'):
        command('btrfs', 'subvolume', 'create', f'/mnt/top/{name}')
    pathlib.Path('/persist').mkdir(exist_ok=True)
    command('mount', '-o', 'subvol=@persist', system, '/persist')
    command('udevadm', 'trigger', '--settle')
    command('systemd-tmpfiles', '--create')
    gone = '22222222-2222-4222-8222-222222222222'
    pathlib.Path('/persist/data-volumes.json').write_text(json.dumps([{'uuid': gone, 'model': 'Old', 'serial': 'GONE-SECRET'}]))

    report = reading('health')
    drives = by_serial(report)
    assert report['protection'] == {'state': 'none', 'canLose': 0}, report
    assert drives['SATA-SECRET']['role'] == 'system'
    assert drives['SATA-SECRET']['errors'] == {'read': 0, 'write': 0, 'corruption': 0}
    assert drives['NVME-SECRET']['role'] == 'unused'
    for serial in ('SATA-SECRET', 'NVME-SECRET'):
        assert drives[serial]['reason'] not in ('unreadable', 'timed-out', 'not-supported'), drives[serial]
    assert drives['GONE-SECRET']['health'] == 'missing'
    virtual = [drive for drive in report['drives'] if drive['reason'] == 'virtual-drive']
    assert virtual and all(drive['health'] == 'unknown' for drive in virtual)

    usage = reading('usage')
    assert {gap['kind'] for gap in usage['notMeasured']} == {'system', 'workspaces', 'apps', 'app-data'}, usage
    command('btrfs', 'quota', 'enable', '/persist')
    command('btrfs', 'quota', 'rescan', '-w', '/persist')
    pathlib.Path('/mnt/top/@nix/system').write_bytes(b'1' * 8 * 1024 * 1024)
    command('sync')
    usage = reading('usage')
    kinds = {share['kind']: share['bytes'] for share in usage['kinds']}
    assert kinds['system'] >= 8 * 1024 * 1024, usage
    assert {gap['kind'] for gap in usage['notMeasured']} == {'apps', 'app-data'}, usage
    assert sum(kinds.values()) == usage['total'] - usage['free'], usage

    journal = command('journalctl', '--no-pager', '-o', 'cat', '-u', 'anima-drive-health', '-u', 'anima-drive-usage')
    assert 'SECRET' not in journal
    for arguments in (['drives', '--erase'], ['protect'], ['usage', '--save', 'x']):
        assert subprocess.run(['anima-os-storage', *arguments], capture_output=True).returncode == 2
    unprivileged = subprocess.run(['runuser', '-u', 'nobody', '--', 'anima-os-storage', 'drives'], capture_output=True, text=True)
    assert unprivileged.returncode == 1 and unprivileged.stdout == ""
    command('umount', '/persist', '/mnt/top')
  '';
in pkgs.testers.runNixOSTest {
  name = "anima-os-drives";
  nodes.machine = {
    imports = [ drives ];
    environment.systemPackages = with pkgs; [ storage python3 util-linux btrfs-progs ];
    # The test makes /persist itself, so the timers and the folder wait for it.
    systemd.timers.anima-drive-health.enable = false;
    systemd.timers.anima-drive-usage.enable = false;
    virtualisation = {
      memorySize = 1024;
      qemu.options = [
        (drive "sata") "-device ahci,id=ahci" "-device ide-hd,drive=sata,bus=ahci.0,serial=SATA-SECRET"
        (drive "nvm") "-device nvme,drive=nvm,serial=NVME-SECRET"
      ];
    };
  };
  testScript = ''
    machine.start()
    machine.wait_for_unit("multi-user.target")
    machine.succeed("${pkgs.python3}/bin/python3 ${scenario}", timeout=600)
  '';
}
