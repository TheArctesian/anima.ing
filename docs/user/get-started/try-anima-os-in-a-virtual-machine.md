# Try Anima OS in a virtual machine

This page shows how to install the Anima OS preview in a virtual machine, so that you can try it without a spare PC.

**Anima OS is a preview.** Use it to look around, not for work or data that you need to keep. A virtual machine keeps the preview in a few files on your computer. The installer erases only the virtual disk that you give it.

## What is not supported

- **ARM.** Anima OS runs only on 64-bit Intel and AMD PCs (x86-64). There is no Apple Silicon or Snapdragon version.
- **Speed on an Apple Silicon Mac.** The Mac must emulate an Intel or AMD PC in software. It works, but it is slow. Each click or key can take up to a minute to show. See [How long it takes](#how-long-it-takes).
- **Secure Boot and BIOS.** The virtual machine must start with UEFI, and Secure Boot must be off.
- **Disk encryption.** The installer does not offer it.
- **Dual boot and repair.** An installation erases the whole disk that you select.
- **Proof of real hardware.** A virtual machine does not show if Anima OS works on your PC, its Wi-Fi or its graphics card. We have not qualified any PC model yet.

## What you need

| | Minimum | We recommend |
| --- | --- | --- |
| Computer | A 64-bit Intel or AMD computer with virtualisation turned on, or an Apple Silicon Mac if you can wait | Intel or AMD |
| Memory for the virtual machine | We test with 8 GB | 8 GB, on a computer with 16 GB or more |
| Virtual disk | 32 GB. The installer refuses a smaller disk | 128 GB. The file starts small and grows as you use it |
| Free space on your computer | 25 GB. The installer file and a new installation used about 6.5 GB, and updates need more | 50 GB or more, if you plan to add applications |

Anima OS updates itself. While the virtual machine runs, it checks for a new version, downloads it and can restart into it at night. Each update makes the virtual disk file bigger. We did not try an update for this page.

You do not need an Anima account to install Anima OS and look around. You need one, or a hub of your own, to add the virtual machine to your devices.

## Choose a virtual machine program

| Program | Works on | Tested with this page |
| --- | --- | --- |
| [QEMU](https://www.qemu.org/download/) | macOS and Linux | Partly. See [What we tried](#what-we-tried) |
| Another program, such as UTM, virt-manager or VirtualBox | Depends on the program | No. Use the settings in [Other programs](#other-programs) |

We recommend QEMU, because our own tests of Anima OS use it.

## 1. Download the preview

1. Make a folder for the files.

   ```sh
   mkdir -p ~/anima-os-vm
   ```

2. Open the folder. Run each later command on this page in it.

   ```sh
   cd ~/anima-os-vm
   ```

3. Download the newest preview. The file is about 2.7 GB.

   ```sh
   curl -fL -o anima-os-x86_64.iso https://www.anima.ing/download/os
   ```

4. Show the published version, size and checksum.

   ```sh
   curl -fsSL 'https://www.anima.ing/download/os?format=json'
   ```

5. Calculate the checksum of your file. On macOS:

   ```sh
   shasum -a 256 anima-os-x86_64.iso
   ```

   On Linux:

   ```sh
   sha256sum anima-os-x86_64.iso
   ```

6. Compare the result with the `sha256` value of step 4. If they differ, delete the file. Then download it again.

The checksum shows that the download is complete and is the file that we published. It comes from the same website, so it is not a separate signature.

## 2. Make the virtual machine

### On a Mac

1. Install QEMU with [Homebrew](https://brew.sh).

   ```sh
   brew install qemu
   ```

2. Make the virtual disk.

   ```sh
   qemu-img create -f qcow2 anima-os.qcow2 128G
   ```

3. Copy the UEFI settings file. The virtual machine writes to this copy.

   ```sh
   cp "$(brew --prefix)/share/qemu/edk2-i386-vars.fd" anima-os-vars.fd
   ```

   The name says `i386`, but it is the correct file for a 64-bit virtual machine.

4. Start the installer.

   ```sh
   qemu-system-x86_64 -machine q35 -accel tcg -cpu max -smp 2 -m 8192 \
     -drive if=pflash,format=raw,readonly=on,file="$(brew --prefix)/share/qemu/edk2-x86_64-code.fd" \
     -drive if=pflash,format=raw,file=anima-os-vars.fd \
     -drive file=anima-os.qcow2,format=qcow2,if=virtio \
     -nic user,model=virtio-net-pci -device qemu-xhci -device usb-tablet \
     -cdrom anima-os-x86_64.iso
   ```

   On an Intel Mac, write `-accel hvf` in place of `-accel tcg -cpu max`. It is much faster.

### On Linux

We have not tested these commands on Linux. Our automatic tests use the same machine type, firmware and disk settings there.

1. Install QEMU and the UEFI firmware. On Ubuntu or Debian:

   ```sh
   sudo apt install qemu-system-x86 qemu-utils ovmf
   ```

2. Make the virtual disk.

   ```sh
   qemu-img create -f qcow2 anima-os.qcow2 128G
   ```

3. Copy the UEFI settings file. The virtual machine writes to this copy.

   ```sh
   cp /usr/share/OVMF/OVMF_VARS_4M.fd anima-os-vars.fd
   ```

4. Start the installer.

   ```sh
   qemu-system-x86_64 -machine q35 -accel kvm -cpu host -smp 2 -m 8192 \
     -drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
     -drive if=pflash,format=raw,file=anima-os-vars.fd \
     -drive file=anima-os.qcow2,format=qcow2,if=virtio \
     -nic user,model=virtio-net-pci -device qemu-xhci -device usb-tablet \
     -cdrom anima-os-x86_64.iso
   ```

   If QEMU cannot open `/dev/kvm`, turn on virtualisation in the firmware settings of your computer. Then check that your account may use KVM.

On other distributions, the two firmware files can have a different name or folder. Use the plain pair, without `secure`, `secboot`, `ms` or `snakeoil` in the name. The others are for Secure Boot.

### Other programs

Make a new virtual machine with these settings. We have not tested them in each program.

| Setting | Value |
| --- | --- |
| Processor type | x86-64, also called Intel/AMD 64-bit. On an Apple Silicon Mac, choose to emulate, not to virtualise |
| System type, if the program asks | Linux, 64-bit |
| Firmware | UEFI, not BIOS |
| Secure Boot | Off |
| Processors | 2 or more |
| Memory | 8 GB (8192 MB) |
| Disk | A new virtual disk of 128 GB that grows as you use it |
| Disk connection, also called bus or controller | VirtIO, SATA or NVMe. Do not use the SCSI disk of Hyper-V or VMware: the installed system has no driver to start from it. Do not use USB: the installer refuses it |
| Network | NAT, also called shared network. Do not use a bridge |
| CD/DVD drive | The file `anima-os-x86_64.iso` |

## 3. Install Anima OS

The installer opens by itself and fills the window of the virtual machine. The list on the left shows which page you are on.

1. On **Welcome**, select **Continue**.
2. On **Network**, select **Continue**. The virtual machine uses the network of your computer, so "No Wi-Fi adapter detected" is normal. The installation also works offline.
3. On **Keyboard**, choose your layout. Select **Continue**.
4. On **Account**, type a password of at least 12 characters in both fields. Select **Continue**. Keep this password: you need it to unlock Anima OS.
5. On **Storage**, check that **Install Anima OS on** shows your virtual disk, for example `/dev/vda · 128 GiB`. If it does not, choose the disk in the list. Select **Continue**.
6. On **Review**, check that your virtual disk is the only disk under **Erase and install Anima OS**.
7. Select the box **I authorize erasing this disk.**
8. Select **Erase disk and install**.
9. Wait for **Installation complete**. The progress bar can stay still for several minutes.
10. Select **Shut down**. The virtual machine closes.

## 4. Start and sign in

1. Start the virtual machine without the installer. Use this command each time you want to start it again. On an Apple Silicon Mac:

   ```sh
   qemu-system-x86_64 -machine q35 -accel tcg -cpu max -smp 2 -m 8192 \
     -drive if=pflash,format=raw,readonly=on,file="$(brew --prefix)/share/qemu/edk2-x86_64-code.fd" \
     -drive if=pflash,format=raw,file=anima-os-vars.fd \
     -drive file=anima-os.qcow2,format=qcow2,if=virtio \
     -nic user,model=virtio-net-pci -device qemu-xhci -device usb-tablet
   ```

   On an Intel Mac, make the same change as before. On Linux:

   ```sh
   qemu-system-x86_64 -machine q35 -accel kvm -cpu host -smp 2 -m 8192 \
     -drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
     -drive if=pflash,format=raw,file=anima-os-vars.fd \
     -drive file=anima-os.qcow2,format=qcow2,if=virtio \
     -nic user,model=virtio-net-pci -device qemu-xhci -device usb-tablet
   ```

   In another program, remove the file `anima-os-x86_64.iso` from the CD/DVD drive. Then start the virtual machine.

2. Wait for the lock screen, **Local session locked**.
3. Select the field **Owner password**. Type the password that you chose. Press Enter.
4. Wait for the page **Overview** with the section **Local resources**. If you see it, Anima OS is installed.

On an emulated Mac, wait after you press Enter, and do not type the password again. The keys show late, but they are not lost.

The account is named `admin`. You need the name if you open a text console or sign in with SSH.

### Add it to your devices

This step is optional. It adds the virtual machine to your real device list. We have not tried it in a virtual machine for this page.

With an Anima account:

1. On **Overview**, select **Sign in to Anima**.
2. Sign in to your Anima account in the window that opens.
3. Select **Add this computer**.
4. Check that the virtual machine is in the device list of the app. Its name starts with `anima-node-`.

With a hub of your own:

1. On a computer where `anima` is signed in to your hub, make an install code. The code is a secret.

   ```sh
   anima link install anima-os-vm
   ```

2. In the virtual machine, on **Overview**, select **Use your own hub**.
3. Type the code in the field **Install code**. The code is long, and the QEMU window does not share the clipboard of your computer, so you must type it by hand.
4. Select **Connect this computer**.
5. Check that the virtual machine is in the device list of the app.

## How long it takes

We measured one run on an Apple M5 Pro Mac, which emulated the virtual machine. Your times can differ. We have not measured an Intel or AMD computer, which should be much faster because it does not emulate.

| Step | Time on the Apple Silicon Mac |
| --- | --- |
| Start the installer | About 2 minutes |
| Install, after **Erase disk and install** | About 20 minutes |
| Start Anima OS, until the lock screen | About 2 to 3 minutes |
| Unlock | About 1 minute, and longer after the first start |

## Remove it

1. If you added the virtual machine to your devices, delete it there first. Open the settings of the device in the app. Select **Delete device**. This also deletes its checks and history.
2. In Anima OS, select **Shut down** at the bottom of the window.
3. Select **Shut down** again to confirm. The virtual machine closes.
4. Delete the virtual disk, the UEFI settings and the installer.

   ```sh
   rm ~/anima-os-vm/anima-os.qcow2 ~/anima-os-vm/anima-os-vars.fd ~/anima-os-vm/anima-os-x86_64.iso
   ```

5. Remove the empty folder. The command fails if other files are still in it.

   ```sh
   rmdir ~/anima-os-vm
   ```

Everything in the virtual machine is now gone. In another program, delete the virtual machine together with its disk.

## What we tried

We followed this page on 29 December 2026 with preview `20261228231306`, QEMU 11.1.4 and an Apple M5 Pro Mac. We ran QEMU without its window and sent the clicks and keys through its control connection.

| Step | Tried |
| --- | --- |
| Download and checksum on a Mac | Yes |
| Make and start the virtual machine on an Apple Silicon Mac | Yes, with QEMU already installed |
| Install, shut down, start without the installer, unlock | Yes |
| Shut down from Anima OS, delete the files | Yes |
| The QEMU window, and `brew install qemu` | No |
| An Intel Mac, Linux or Windows computer | No |
| UTM, virt-manager, VirtualBox and other programs | No |
| Sign in to Anima, use your own hub, delete the device | No |
