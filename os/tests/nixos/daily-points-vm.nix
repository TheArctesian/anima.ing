# Whether daily restore points with full Btrfs quotas are fast enough for a small home server
# (OS3-R39, R-992). It prints what it measured and ends with one answer, YES or NO.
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
    from concurrent.futures import ThreadPoolExecutor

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
        def __init__(self):
            self.place, self.pauses, self.running = pathlib.Path(folders()[0]["path"]), [], True

        def __enter__(self):
            self.pool = ThreadPoolExecutor()
            self.programs = [self.pool.submit(self.stream), self.pool.submit(self.save)]
            return self

        def __exit__(self, *_):
            self.running = False
            for program in self.programs:
                # An error of the program comes out here. A load that stopped measures nothing.
                program.result()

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

    def lists_beside(work):
        """The times of the list, while a page of the console asks for it and the work runs.

        Beside it, the same counts read from the drive without the folder service: they tell whether a
        slow list waits for the service or for the drive. And for how long a change ran at most that a
        list did not show yet."""
        times, counts, changes, done = [], [], [0], threading.Event()
        places = [folder["path"] for folder in folders()]
        def look():
            while not done.is_set():
                times.append(timed(lambda: changes.append(ask("list")["changeSeconds"] or 0)))
                done.wait(1)
        def count():
            for place in places:
                run("btrfs", "--format", "json", "qgroup", "show", "-f", place)
        def look_at_the_drive():
            while not done.is_set():
                counts.append(timed(count))
                done.wait(1)
        with ThreadPoolExecutor() as pool:
            page, drive = pool.submit(look), pool.submit(look_at_the_drive)
            try:
                work()
            finally:
                done.set()
            page.result()
            drive.result()
        return {"list": times, "counts without the service": counts, "running change in a list": changes}

    def reads():
        return {"240 random reads": [random_reads(240)]}

    def quiet():
        forget()
        with Load() as load:
            time.sleep(8)
        change()
        forget()
        return {"save beside other writes only": load.pauses, "list of the folders": [timed(folders)]}

    def make():
        forget()
        with Load() as load:
            made = [timed(lambda: ask("restore-point", "add", folder["id"])) for folder in folders()]
        return {"make a point": made, "save beside the points": load.pauses}

    def remove():
        answers, clears = [], []
        forget()
        with Load() as load:
            for folder in folders()[:4]:
                # The oldest point differs most from the files of today.
                oldest = ask("restore-point", "list", folder["id"])["points"][0]["id"]
                words = ["restore-point", "remove", folder["id"], oldest, "--confirm", folder["name"]]
                start = time.monotonic()
                answers.append(timed(lambda: ask(*words)))
                wait_until_cleared()
                clears.append(time.monotonic() - start)
        return {"remove a point, answer": answers, "remove a point, all space back": clears,
                "save beside the points": load.pauses}

    def whole_day():
        """The real unit."""
        subprocess.run(["systemctl", "reset-failed", "anima-folders-daily.service"], check=False)
        forget()
        with Load() as load:
            start = time.monotonic()
            lists = lists_beside(lambda: run("systemctl", "start", "anima-folders-daily.service"))
            took = time.monotonic() - start
        return {"daily run of all folders": [took], "list of the folders": lists.pop("list"), **lists,
                "save beside the points": load.pauses}

    def little_space():
        """Other files fill the drive. The server removes three points and then looks at all counts."""
        other = "/persist/other-files"
        drive = os.statvfs("/persist")
        run("fallocate", "-l", str(drive.f_bavail * drive.f_frsize - (3 << 30)), other)
        forget()
        looks = []
        def work():
            run("anima-os-folders", "make-room")
            for _ in range(5):
                looks.append(timed(lambda: run("anima-os-folders", "make-room")))
        try:
            with Load() as load:
                lists = lists_beside(work)
            state = ask("list")["room"]["state"]
            assert state in ["other_files", "kept_points"], state
        finally:
            os.remove(other)
            run("sync")
        return {"look at a drive with little space": looks, "list with little space": lists.pop("list"), **lists,
                "save beside the points": load.pauses}

    steps = {"build": build, "change": change, "reads": reads, "quiet": quiet, "make": make,
             "remove": remove, "whole_day": whole_day, "little_space": little_space}
    for name, times in (steps[sys.argv[1]]() or {}).items():
        print(json.dumps([name, statistics.median(times), max(times), len(times)]))
  '';
in
pkgs.testers.runNixOSTest {
  name = "anima-os-daily-points";
  # "Too slow" must be an answer, and not a test that was ended. The script stops before this.
  globalTimeout = 9000;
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
    import time

    began = time.monotonic()

    def left(most):
        """Seconds for one command, so that the answer comes before the limit of the whole test."""
        return max(1, min(most, int(8400 - (time.monotonic() - began))))

    # Seconds, for both drives. The console stops waiting for the list after 10 seconds, so the list
    # has half of that. So has each change, because the folder service makes one at a time, and what a
    # person asks for next waits for it.
    limits = {
        "make a point": 5,
        "remove a point, answer": 5,
        "list of the folders": 5,
        "list with little space": 5,
        "look at a drive with little space": 5,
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
        machine.succeed("systemctl start anima-folders-daily.service", timeout=left(900))

    # What took too long, in words.
    too_slow: list[str] = []

    # One point takes more than half of its limit on the slow drive, so one pause of the build machine
    # can pass the limit. When each median is within its limit, the step runs one time more, and that
    # run decides. A folder that is always slow fails both. The list of the folders waits for no
    # change, so one slow answer is a NO at once.
    once_too_slow: list[str] = []

    def stopped_commands():
        shown = machine.succeed("journalctl --no-pager -o cat -u anima-folders-broker")
        return shown.count("did not end in time")

    def measured_step(drive, step):
        """The median and the longest time of each thing in this step, or None when it cannot go on."""
        most = left(1500 if step == "whole_day" else 600)
        stopped = stopped_commands()
        status, shown = machine.execute(f"python3 ${measure} {step}", timeout=most)
        if status == 124:
            too_slow.append(f"{drive}: {step} did not end in {most} s")
            print(f"MEASURED {too_slow[-1]}", flush=True)
            return None
        if stopped_commands() > stopped:
            too_slow.append(f"{drive}: {step}: a command of the folder service did not end in two minutes")
            print(f"MEASURED {too_slow[-1]}", flush=True)
            if status != 0:
                return None
        assert status == 0, f"{step} failed, so it measured nothing: {shown}"
        times: dict[str, tuple[float, float]] = {}
        for name, median, longest, count in map(json.loads, shown.splitlines()):
            limit = f"limit {limits[name]} s" if name in limits else "to compare"
            print(f"MEASURED {drive}: {step}: {name}: median {median:.3f} s, longest {longest:.3f} s of {count} ({limit})", flush=True)
            times[name] = (median, longest)
        return times

    def measured(drive, day):
        """Print what a day costs with this drive, each number as soon as it is known."""
        # A step that ran out of time can leave its file and its run.
        machine.succeed("systemctl stop anima-folders-daily.service; rm -f /persist/other-files; sync", timeout=left(600))
        on(day)
        longest: dict[str, float] = {}
        for step in ["reads", "quiet", "make", "remove", "whole_day", "little_space"]:
            times = measured_step(drive, step)
            known = times or {}
            over = [name for name, (_, most) in known.items() if most > limits.get(name, most)]
            sure = [name for name in over if name == "list of the folders" or known[name][0] > limits[name]]
            if over and not sure and step in ["make", "whole_day"]:
                once_too_slow.append(f"{drive}: {step}: {over}")
                print(f"MEASURED {once_too_slow[-1]}: one was over the limit, so the step runs again", flush=True)
                # The same work again: other files changed, and the daily run needs a day with no point.
                if step == "whole_day":
                    on(day + 1)
                machine.succeed("python3 ${measure} change", timeout=left(300))
                times = measured_step(drive, step)
            if times is None:
                return longest
            for name, (_, most) in times.items():
                longest[name] = max(most, longest.get(name, 0.0))
        too_slow.extend(f"{drive}: {name}" for name, limit in limits.items() if longest[name] > limit)
        return longest

    def everything():
        machine.wait_for_unit("multi-user.target")
        machine.succeed("mkfs.btrfs -f /dev/vdb && mkdir -p /persist && mount /dev/vdb /persist")
        machine.succeed("systemd-tmpfiles --create --prefix=/persist --prefix=/run/anima-os")
        machine.succeed("systemctl start anima-folders-broker.service")

        with subtest("twelve folders of 5000 small files, with eleven points each"):
            on(1)
            machine.succeed("python3 ${measure} build", timeout=left(900))
            # Three Sundays, and then each day of the week that ends on Sunday 27 January.
            for day in [6, 13, 20, 21, 22, 23, 24, 25, 26, 27]:
                on(day)
                machine.succeed("python3 ${measure} change", timeout=left(300))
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
            fast = measured("fast drive", 28)

        with subtest("a drive about as slow as a hard drive"):
            machine.send_monitor_command(f"block_set_io_throttle drive2 {120 << 20} 0 0 120 0 0")
            shown = machine.send_monitor_command("info block drive2")
            assert "iops=120 " in shown, shown
            hard = measured("120 operations each second", 30)
            reads = "240 random reads"
            assert hard.get(reads, 9) > 1.5 > fast.get(reads, 0), "the limit of the drive does not work"

        with subtest("the counts are still right"):
            checked = json.loads(machine.succeed("anima-os-folders check"))["data"]["differences"]
            assert checked == [], checked

    answer = "NONE, the test failed before the end"
    try:
        everything()
        answer = "YES"
    except Exception:
        if not too_slow and stopped_commands():
            too_slow.append("a command of the folder service did not end in two minutes")
        raise
    finally:
        if too_slow:
            answer = f"NO, too slow: {too_slow}"
        print(f"MEASURED over a limit one time: {once_too_slow or 'nothing'}", flush=True)
        print(f"MEASURED ANSWER, daily points with full quotas: {answer}", flush=True)
    assert answer == "YES", answer
  '';
}
