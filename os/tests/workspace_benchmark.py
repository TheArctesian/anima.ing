"""Count the steps that fail because of the computer and not because of the agent.

`python3 workspace_benchmark.py BEFORE AFTER` compares running workspace containers. No model takes
part: each step is a correct command that a coding agent often gives, so each failure is one that
the computer causes. The same steps run in each container, `--runs` times, each in a new folder.
A step passes only when each of its runs passes. The result says nothing about how often an agent
gives these commands, and it is no comparison with a different operating system.
"""

import argparse
import concurrent.futures
import json
import subprocess
import time

# (group, name, commands). The commands are fixed before a run; do not remove one because it fails.
STEPS = [
    ('files', 'search the project', 'mkdir s && echo needle > s/a && rg -q needle s && grep -rq needle s'),
    ('files', 'find files by name', 'touch a.txt && test "$(fd a.txt)" = a.txt && find . -name a.txt | grep -q a'),
    ('files', 'apply a patch', "echo a > f && printf -- '--- f\\n+++ f\\n@@ -1 +1 @@\\n-a\\n+b\\n' | patch -s f && grep -q b f"),
    ('files', 'compare two files', 'echo a > a; echo b > b; diff a b > d || test $? = 1; test -s d'),
    ('files', 'read JSON', "echo '{\"a\":1}' | jq -e '.a==1'"),
    ('files', 'make and open a zip archive', 'echo a > a && zip -q z.zip a && rm a && unzip -q z.zip && test -f a'),
    ('files', 'make and open a tar.gz archive', 'echo a > a && tar czf z.tgz a && rm a && tar xzf z.tgz && test -f a'),
    ('files', 'open a tar.xz archive', 'echo a > a && tar cJf z.txz a && rm a && tar xJf z.txz && test -f a'),
    ('files', 'write 400 MB in /tmp', 'f=$(mktemp -p /tmp); trap "rm $f" EXIT; dd if=/dev/zero of=$f bs=1M count=400 status=none'),
    ('git', 'commit a change', 'git init -q . && touch a && git add a && git commit -qm one'),
    ('git', 'clone a public project', 'git clone -q --depth 1 https://github.com/octocat/Hello-World r && test -f r/README'),
    ('git', 'use the GitHub command line', 'gh --version'),
    ('build', 'compile C', "echo 'int main(void){return 0;}' > a.c && gcc a.c -o a && ./a"),
    ('build', 'compile C++', "echo '#include <string>\nint main(){return std::string().size();}' > a.cc && g++ a.cc -o a && ./a"),
    ('build', 'run a Makefile', "printf 'all:\\n\\ttouch done\\n' > Makefile && make -s && test -f done"),
    ('build', 'build with CMake', 'command -v cmake'),
    ('build', 'find OpenSSL for a build', 'pkg-config --exists openssl'),
    ('build', 'install Rust and compile',
     'export RUSTUP_HOME=$PWD/r CARGO_HOME=$PWD/c && curl -fsS https://sh.rustup.rs | sh -s -- -yq --profile minimal --no-modify-path'
     " && echo 'fn main(){}' > a.rs && c/bin/rustc a.rs && ./a"),
    ('build', 'download Go and compile',
     'case $(uname -m) in x86_64) a=amd64;; *) a=arm64;; esac; curl -fsSL https://go.dev/dl/go1.25.0.linux-$a.tar.gz | tar xz'
     " && printf 'package main\\nfunc main(){}\\n' > a.go && GOCACHE=$PWD/g go/bin/go run a.go"),
    ('javascript', 'npm package with native code',
     "npm init -y && npm i better-sqlite3 && node -e 'new (require(\"better-sqlite3\"))(\":memory:\")'"),
    ('javascript', 'compile a native npm package',
     'npm init -y && npm i --build-from-source bufferutil && node -e \'require("bufferutil")\''),
    ('javascript', 'build a web page with Vite', 'npm init -y && npm i vite && echo "<p>x" > index.html && npx vite build'),
    ('javascript', 'install with pnpm', 'npm init -y && pnpm add nanoid && test -d node_modules/nanoid'),
    ('javascript', 'install and run with Bun', "bun init -y && bun add nanoid && bun -e 'import(\"nanoid\")'"),
    ('javascript', 'install a global npm program', 'npm i -g semver && semver 1.2.3'),
    ('python', 'make a virtual environment and use pip',
     'python3 -m venv v && v/bin/pip install -q requests && v/bin/python -c "import requests"'),
    ('python', 'NumPy with pip', 'python3 -m venv v && v/bin/pip install -q numpy && v/bin/python -c "import numpy"'),
    ('python', 'install with uv', 'uv venv -q v && uv pip install -q --python v pytest && v/bin/pytest --version'),
    ('python', 'a different Python version', 'uv venv -q --managed-python --python 3.12 v && v/bin/python -c "import ssl, sqlite3"'),
    ('python', 'pip with no virtual environment', 'pip --version'),
    ('data', 'query SQLite', "test \"$(sqlite3 a.db 'select 6*7')\" = 42"),
    ('browser', 'draw a page to a picture', 'echo "<p>x" > p.html && chromium --screenshot=$PWD/p.png file://$PWD/p.html && test -s p.png'),
    ('browser', 'run a Playwright test',
     'npm init -y && npm i playwright && npx playwright install chromium-headless-shell && node -e \'(async()=>{const b=await'
     ' require("playwright").chromium.launch();await b.newPage();await b.close()})()\''),
    ('system', 'run a downloaded Linux program',
     'case $(uname -m) in x86_64) a=x86_64;; *) a=aarch64;; esac; curl -fsSL '
     'https://github.com/sharkdp/hyperfine/releases/download/v1.19.0/hyperfine-v1.19.0-$a-unknown-linux-gnu.tar.gz'
     ' | tar xz --strip-components=1 && ./hyperfine --version'),
    ('system', 'install a system package', 'apt-get --version'),
    ('system', 'look at processes and ports', 'ps aux && (ss -ltn || cat /proc/net/tcp)'),
]


def attempt(container, commands, limit):
    # The folder and the caches of the step go, so that no run helps the next one. TMPDIR is on disk,
    # as the runner gives it to each agent.
    script = ('folder=$(mktemp -d -p "$HOME"); cd "$folder"; mkdir .tmp; '
              'export TMPDIR=$folder/.tmp XDG_CACHE_HOME=$folder/.cache npm_config_cache=$folder/.npm\n'
              f'( set -e; {commands} ) </dev/null; status=$?; cd /; chmod -R u+w "$folder"; rm -rf "$folder"; exit $status')
    begin = time.monotonic()
    try:
        done = subprocess.run(['docker', 'exec', '--user=1000:1000', container, 'timeout', '-k', '5', str(limit),
                               '/bin/bash', '-c', script], capture_output=True, timeout=limit + 30)
        status, said = done.returncode, (done.stderr or done.stdout).decode(errors='replace').strip()
    except subprocess.TimeoutExpired:
        status, said = 124, 'no answer'
    return {'ok': status == 0, 'status': status, 'seconds': round(time.monotonic() - begin, 1), 'said': said[-300:]}


def measure(container, runs, limit):
    def one(step):
        return [attempt(container, step[2], limit) for _ in range(runs)]
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        return list(pool.map(one, STEPS))


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('containers', nargs='+')
    parser.add_argument('--runs', type=int, default=3)
    parser.add_argument('--limit', type=int, default=150, help='seconds for one step')
    parser.add_argument('--output', help='a JSON file for each result')
    options = parser.parse_args()
    with concurrent.futures.ThreadPoolExecutor() as pool:
        found = dict(zip(options.containers, pool.map(
            lambda name: measure(name, options.runs, options.limit), options.containers)))
    print('| Group | Step | ' + ' | '.join(options.containers) + ' |')
    print('| --- | --- |' + ' --- |' * len(options.containers))
    for index, (group, name, _) in enumerate(STEPS):
        cells = [f'{sum(run["ok"] for run in found[one][index])}/{options.runs}' for one in options.containers]
        print(f'| {group} | {name} | ' + ' | '.join(cells) + ' |')
    for one in options.containers:
        passed = sum(all(run['ok'] for run in runs) for runs in found[one])
        print(f'{one}: {passed} of {len(STEPS)} steps pass each time; {len(STEPS) - passed} fail')
    if options.output:
        rows = [{'group': group, 'step': name, 'commands': commands,
                 'results': {one: found[one][index] for one in options.containers}}
                for index, (group, name, commands) in enumerate(STEPS)]
        with open(options.output, 'w') as file:
            json.dump(rows, file, indent=1)


if __name__ == '__main__':
    main()
