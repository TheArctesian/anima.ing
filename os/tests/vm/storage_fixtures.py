"""Representative disk layouts for the disposable ISO guests, never host drives."""
import base64
from pathlib import Path
from struct import pack

CASES = (
    'clean', 'reinstall', 'interrupted', 'swap', 'windows', 'ubuntu', 'fedora',
    'almalinux', 'proxmox', 'truenas', 'intel-rst', 'storage-spaces', 'raid',
    'luks', 'orphan', 'media-mount',
)

PROTECTED = {'intel-rst': 'Intel RST', 'storage-spaces': 'Storage Spaces'}


def prepare(output: Path, case: str):
    """Seed protected members before the harness hashes the unselected disk."""
    if case == 'almalinux':
        for name in ('data.raw', 'extra.raw'):
            with (output / name).open('xb') as disk:
                disk.truncate(40 * 1024**3)
    if case in PROTECTED:
        path = output / 'sentinel.raw'
        if path.is_symlink() or not path.is_file():
            raise ValueError('Expected a disposable regular sentinel image')
        with path.open('r+b') as disk:
            if disk.read(25) != b'ANIMA_ISO_UNSELECTED_DISK':
                raise ValueError('Wrong sentinel image')
            if case == 'intel-rst':
                # Intel metadata signature on the penultimate 512-byte sector.
                disk.seek(-1024, 2)
                disk.write(b'Intel Raid ISM Cfg Sig. 1.3.00')
            else:
                # Protective MBR entry for Windows Storage Spaces.
                disk.seek(446)
                disk.write(pack('<4xB3xII', 0xe7, 2048, 1024 * 1024))
                disk.seek(510)
                disk.write(b'\x55\xaa')


def zfs_label():
    """Synthetic exported vdev label for libblkid, without loading ZFS."""
    label = pack('>BBHII', 1, 1, 0, 0, 1)
    for name, number in [(b'guid', 81729), (b'state', 1), (b'txg', 9), (b'pool_guid', 81730)]:
        key = name + bytes(-len(name) % 4)
        size = 12 + len(key) + 16
        label += pack('>III', size, size, len(name)) + key + pack('>IIQ', 8, 1, number)
    return base64.b64encode(label + bytes(8)).decode('ascii')


def partition(machine, device, label):
    machine.command(f'parted -s {device} mklabel gpt mkpart {label} 1MiB 1025MiB; '
                    f'udevadm settle; test -b {device}1')


def volume_group(machine, case):
    vg = {'ubuntu': 'ubuntu-vg', 'almalinux': 'almalinux', 'proxmox': 'pve'}[case]
    members = '/dev/vda1'
    if case == 'almalinux':
        for disk in ('/dev/vdc', '/dev/vdd'):
            partition(machine, disk, case)
            members += f' {disk}1'
    machine.command(f'vgcreate {vg} {members}; lvcreate -y -l 100%FREE -n root {vg}; '
                    f'udevadm settle; mkfs.ext4 -q /dev/{vg}/root', timeout=120)


def setup_partition(machine, case):
    partition(machine, '/dev/vda', case)
    if case in ('ubuntu', 'almalinux', 'proxmox'):
        volume_group(machine, case)
        return
    commands = {
        'swap': 'mkswap /dev/vda1; swapon /dev/vda1',
        'windows': 'mkntfs -Q -L Windows /dev/vda1',
        'fedora': 'mkfs.btrfs -L Fedora /dev/vda1',
        'truenas': f"printf %s {zfs_label()} | base64 -d | dd of=/dev/vda1 bs=1024 seek=16 conv=notrunc",
        'raid': 'mdadm --create /dev/md0 --metadata=1.2 --level=1 --raid-devices=2 '
                '--run --assume-clean /dev/vda1 missing',
        'luks': 'printf fixture | cryptsetup luksFormat --batch-mode --type luks1 '
                '--iter-time 50 --key-file - /dev/vda1',
        'orphan': 'pvcreate /dev/vda1',
        'media-mount': 'mkfs.vfat /dev/vda1; udevadm settle; mkdir -p /run/media/fixture; '
                       'mount -t vfat /dev/vda1 /run/media/fixture',
    }
    machine.command(commands[case], timeout=120)


def seed(machine, case):
    if case not in CASES:
        raise ValueError('Unknown disk fixture')
    if case in ('clean', 'reinstall', 'interrupted'):
        return
    if case in PROTECTED:
        check = f'select(.path == "/dev/vdb") | .eligible == false and (.reason | contains("{PROTECTED[case]}"))'
    else:
        setup_partition(machine, case)
        machine.command('udevadm trigger --action=change /sys/class/block/vda1; udevadm settle')
        check = 'select(.path == "/dev/vda") | .eligible'
        hints = {
            'windows': ['NTFS', 'Possible Windows'], 'fedora': ['Btrfs', 'Possible Fedora'],
            'truenas': ['ZFS pool', 'Possible TrueNAS'], 'ubuntu': ['LVM', 'Possible Ubuntu'],
            'proxmox': ['LVM', 'Possible Proxmox'], 'almalinux': ['LVM', 'Possible AlmaLinux'],
            'raid': ['Linux RAID'], 'orphan': ['LVM'], 'luks': ['LUKS encryption'],
            'swap': ['Mounted or in use'], 'media-mount': ['Mounted or in use'],
        }
        for hint in hints[case]:
            check += f' and (.detected | index("{hint}") != null)'
        if case not in ('windows', 'fedora'):
            check += ' and .release'
        if case == 'almalinux':
            check += ' and .linked == ["/dev/vda","/dev/vdc","/dev/vdd"]'
        if case == 'swap':
            check += ' and (.reason | contains("stop swap"))'
    machine.command(f"anima-os-install inventory | tee /run/fixture.json | jq -e '.[] | {check}' "
                    "|| { cat /run/fixture.json; exit 1; }", timeout=90)
