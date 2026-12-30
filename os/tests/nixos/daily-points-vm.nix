# Whether daily restore points with full Btrfs quotas are fast enough for a small home server
# (OS3-R39, R-NEW-quotaswait). It prints what it measured and ends with one answer, YES or NO.
#
# A machine of a build farm has a fast SSD, so everything is measured two times: with that drive,
# and with a limit of 120 operations and 120 MiB each second, which is about a hard drive. The limit
# makes each operation equally slow. A real hard drive is faster in a row and slower far apart. What
# this cannot show: millions of files, many TB, a drive that is nearly full or in pieces, a shingled
# drive, and a server with little memory for its applications.
{ pkgs, workspaceRoot }:
let
  synchronize = import ./synchronize-clock.nix { inherit pkgs; };
  measure = pkgs.writeText "measure-daily-points.py" ''
    import json, mmap, os, pathlib, random, statistics, subprocess, sys, threading, time

    FOLDERS = 12
    FILES = 5000

    def run(*words):
        return subprocess.run(words, check=True, capture_output=True, text=True).stdout

    def ask(*words):
        return json.loads(run("anima-os-folders", *words))["data"]

    def timed(work):
        start = time.monotonic()
        work()
        return time.monotonic() - start

    def folders():
        return sorted(ask("list")["folders"], key=lambda folder: folder["name"])

    def write(place, number):
        """A small file, as documents, thumbnails and settings are."""
        directory = pathlib.Path(place, str(number % 100))
        directory.mkdir(exist_ok=True)
        (directory / str(number)).write_bytes(os.urandom(random.randrange(500, 12000)))

    def build():
        for number in range(FOLDERS):
            ask("create", "--name", f"Folder {number:02}", "--limit", str(1 << 30))
        for folder in folders():
            for number in range(FILES):
                write(folder["path"], number)
        run("sync")

    def change():
        """What a day changes: 100 files of each folder, all over it."""
        for folder in folders():
            for number in random.sample(range(FILES), 100):
                write(folder["path"], number)

    def wait_until_cleared():
        while run("btrfs", "subvolume", "list", "-d", "/persist"):
            time.sleep(0.05)
        run("btrfs", "filesystem", "sync", "/persist")

    def forget():
        """A server reads its trees from the drive again after a day of other work."""
        run("sync")
        pathlib.Path("/proc/sys/vm/drop_caches").write_text("3")

    class Load:
        """Two programs beside the work: one writes 4 MiB each second, as a copy or a camera does, and
        one saves 4 KiB with fsync ten times each second, as a database does."""
        def __init__(self, place):
            self.place, self.pauses, self.running = pathlib.Path(place), [], True
            self.threads = [threading.Thread(target=self.stream), threading.Thread(target=self.save)]

        def __enter__(self):
            for thread in self.threads:
                thread.start()
            return self

        def __exit__(self, *_):
            self.running = False
            for thread in self.threads:
                thread.join()

        def stream(self):
            block, number = os.urandom(1 << 20), 0
            while self.running:
                (self.place / f"stream-{number % 40}").write_bytes(block)
                number += 1
                time.sleep(0.25)

        def save(self):
            with open(self.place / "database", "ab", buffering=0) as file:
                while self.running:
                    def once():
                        file.write(bytes(4096))
                        os.fsync(file.fileno())
                    self.pauses.append(timed(once))
                    time.sleep(0.1)

    def random_reads(count):
        """Seconds for so many reads that no cache answers."""
        drive, buffer = os.open("/dev/vdb", os.O_RDONLY | os.O_DIRECT), mmap.mmap(-1, 4096)
        def read():
            for _ in range(count):
                os.preadv(drive, [buffer], random.randrange(5 << 20) * 4096)
        return timed(read)

    def daily_run(lists):
        """The real unit, while a page of the console asks for the list."""
        done = threading.Event()
        def look():
            while not done.is_set():
                lists.append(timed(folders))
                done.wait(2)
        page = threading.Thread(target=look)
        page.start()
        try:
            run("systemctl", "start", "anima-folders-daily.service")
        finally:
            done.set()
            page.join()

    def longest(values):
        return {"median": statistics.median(values), "longest": max(values), "count": len(values)}

    def points():
        subprocess.run(["systemctl", "reset-failed", "anima-folders-daily.service"], check=False)
        before = random_reads(240)
        all_folders = folders()
        forget()
        with Load(all_folders[0]["path"]) as alone:
            time.sleep(8)
        change()
        forget()
        adds, answers, clears, lists = [], [], [], [timed(folders)]
        with Load(all_folders[0]["path"]) as beside:
            for folder in all_folders:
                adds.append(timed(lambda: ask("restore-point", "add", folder["id"])))
            forget()
            for folder in all_folders[:4]:
                # The oldest point differs most from the files of today.
                oldest = ask("restore-point", "list", folder["id"])["points"][0]["id"]
                words = ["restore-point", "remove", folder["id"], oldest, "--confirm", folder["name"]]
                start = time.monotonic()
                answers.append(timed(lambda: ask(*words)))
                wait_until_cleared()
                clears.append(time.monotonic() - start)
            forget()
            whole = timed(lambda: daily_run(lists))
        print(json.dumps({
            "240 random reads": longest([before]),
            "save beside other writes only": longest(alone.pauses),
            "make a point": longest(adds),
            "remove a point, answer": longest(answers),
            "remove a point, all space back": longest(clears),
            "daily run of all folders": longest([whole]),
            "list of the folders": longest(lists),
            "save beside the points": longest(beside.pauses),
        }))

    {"build": build, "change": change, "points": points}[sys.argv[1]]()
  '';
in
pkgs.testers.runNixOSTest {
  name = "anima-os-daily-points";
  nodes.machine = { lib, ... }: {
    _module.args.workspaceRoot = workspaceRoot;
    imports = [ ../../modules/folders.nix ];
    virtualisation = {
      cores = 2;
      memorySize = 2048;
      additionalPaths = [ measure synchronize ];
      emptyDiskImages = [ 40960 ];
    };
    environment.systemPackages = [ pkgs.btrfs-progs pkgs.python3 ];
    # The test makes the drive first and starts each run itself.
    services.anima-folders.dailyRestorePoints = false;
    systemd.services.anima-folders-broker.wantedBy = lib.mkForce [ ];
    systemd.services.anima-workspace-storage = {
      serviceConfig = { Type = "oneshot"; RemainAfterExit = true; };
      script = "${pkgs.btrfs-progs}/bin/btrfs quota enable /persist";
    };
  };
  testScript = ''
    import json

    # Seconds, for both drives. The folder service does one thing at a time, and the console stops
    # waiting for the list after 10 seconds. So the list, and each answer that it can wait for, has
    # half of that.
    limits = {
        "make a point": 5,
        "remove a point, answer": 5,
        "list of the folders": 5,
        # One run waits at most 30 minutes for space: 12 folders with two points each.
        "remove a point, all space back": 60,
        # At night, and the copy to the USB drive starts half an hour after it.
        "daily run of all folders": 900,
        # Programs that keep files on a server give up after 30 seconds or more.
        "save beside the points": 10,
    }

    def on(day):
        machine.succeed(f"date --set '2030-01-{day:02} 12:00' && python3 ${synchronize}")

    def daily():
        # The unit starts at most six times in half a day.
        machine.execute("systemctl reset-failed anima-folders-daily.service")
        machine.succeed("systemctl start anima-folders-daily.service", timeout=900)

    def measured(drive, day):
        """Print what a day costs with this drive, and give back what took too long."""
        on(day)
        found = json.loads(machine.succeed("python3 ${measure} points", timeout=2400))
        for name, value in found.items():
            limit = f"limit {limits[name]} s" if name in limits else "to compare"
            print(f"MEASURED {drive}: {name}: median {value['median']:.3f} s, longest "
                  f"{value['longest']:.3f} s of {value['count']} ({limit})")
        slow = [f"{drive}: {name}" for name, limit in limits.items() if found[name]["longest"] > limit]
        return found, slow

    machine.wait_for_unit("multi-user.target")
    machine.succeed("mkfs.btrfs -f /dev/vdb && mkdir -p /persist && mount /dev/vdb /persist")
    machine.succeed("systemd-tmpfiles --create --prefix=/persist --prefix=/run/anima-os")
    machine.succeed("systemctl start anima-folders-broker.service")

    with subtest("twelve folders of 5000 small files, with eleven points each"):
        on(1)
        machine.succeed("python3 ${measure} build", timeout=900)
        # Three Sundays, and then each day of the week that ends on Sunday 27 January.
        for day in [6, 13, 20, 21, 22, 23, 24, 25, 26, 27]:
            on(day)
            machine.succeed("python3 ${measure} change", timeout=300)
            daily()
        folders = json.loads(machine.succeed("anima-os-folders list"))["data"]["folders"]
        assert [folder["points"] for folder in folders] == [10] * 12, folders
        for folder in folders:
            machine.succeed(f"anima-os-folders restore-point add {folder['id']}")

    print("MEASURED on:", machine.succeed("uname -r; btrfs --version").split())
    print("MEASURED with:", machine.succeed("btrfs filesystem df /persist"))
    print("MEASURED quotas:", machine.succeed(
        "cd /sys/fs/btrfs/*-*/qgroups && for name in enabled inconsistent mode drop_subtree_threshold; "
        "do echo $name $(cat $name || true); done; echo groups $(btrfs qgroup show /persist | wc -l)"))
    # Else this measures something else: simple quotas, which cost less, or none.
    machine.succeed("grep -x qgroup /sys/fs/btrfs/*/qgroups/mode")

    with subtest("the fast drive of this machine"):
        fast, too_slow = measured("fast drive", 28)

    with subtest("a drive about as slow as a hard drive"):
        machine.send_monitor_command(f"block_set_io_throttle drive2 {120 << 20} 0 0 120 0 0")
        shown = machine.send_monitor_command("info block drive2")
        assert "iops=120 " in shown, shown
        hard, more = measured("120 operations each second", 29)
        too_slow += more
        reads = "240 random reads"
        assert hard[reads]["longest"] > 1.5 > fast[reads]["longest"], "the limit of the drive does not work"

    with subtest("the counts are still right"):
        checked = json.loads(machine.succeed("anima-os-folders check"))["data"]["differences"]
        assert checked == [], checked

    answer = f"NO, too slow: {too_slow}" if too_slow else "YES"
    print(f"MEASURED ANSWER, daily points with full quotas: {answer}")
    assert not too_slow, answer
  '';
}
