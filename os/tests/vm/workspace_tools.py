"""Check the packaged tools of a running workspace container.

`python3 workspace_tools.py CONTAINER` needs no network. With `--network` it also downloads: the
browser, and one program with each package tool.
"""

import subprocess
import sys
import time

# Each check runs as the agent, in a folder of its own.
CHECKS = {
    'the tools answer': r'''
        for tool in bun cc fd file g++ gh git less make node npm patch pkg-config pnpm python3 rg \
                    sqlite3 unzip uv which xz zip; do
          "$tool" --version >/dev/null 2>&1 </dev/null || "$tool" -v >/dev/null 2>&1 </dev/null \
            || { echo "$tool does not start"; exit 1; }
        done''',
    'make builds a C program and a C++ program': r'''
        printf '#include <stdio.h>\nint main(void){puts("c");}\n' > one.c
        printf '#include <iostream>\nint main(){std::cout<<"cpp";}\n' > two.cc
        printf 'all: one two\n' > Makefile
        make --silent && test "$(./one)$(./two)" = ccpp''',
    'a program with the standard Linux loader starts': r'''
        case $(uname -m) in
          x86_64) loader=/lib64/ld-linux-x86-64.so.2 ;;
          aarch64) loader=/lib/ld-linux-aarch64.so.1 ;;
        esac
        printf '#include <iostream>\nint main(){std::cout<<"foreign";}\n' > foreign.cc
        c++ foreign.cc -o foreign -Wl,--dynamic-linker=$loader
        test "$(./foreign)" = foreign
        test "$(env -i ./foreign)" = foreign''',
    'a compiled program names no loader of this image': r'''
        printf 'int main(void){return 0;}' > kept.c && cc kept.c -o kept && ./kept
        readelf -l kept > headers
        grep -q 'interpreter: /lib' headers''',
    'Python loads a native package that names no C++ library folder': r'''
        printf '#include <Python.h>\n#include <string>\n%s\n%s\n' \
          'static PyModuleDef native={PyModuleDef_HEAD_INIT,"native",0,-1,0};' \
          'PyMODINIT_FUNC PyInit_native(){std::string s(99,0);printf("%zu",s.size());return PyModule_Create(&native);}' \
          > native.cc
        headers=$(python3 -c 'import sysconfig; print(sysconfig.get_path("include"))')
        env "NIX_DONT_SET_RPATH_$(uname -m)_unknown_linux_gnu=1" c++ -shared -fPIC -I"$headers" native.cc -o native.so
        test "$(python3 -c 'import native')" = 99
        python3 -m venv --without-pip venv
        test "$(venv/bin/python -c 'import native')" = 99''',
    'an installed command is found after the packaged ones': r'''
        mkdir -p ~/.local/bin
        printf '#!/bin/bash\necho planted\n' | tee ~/.local/bin/git > ~/.local/bin/anima-installed
        chmod +x ~/.local/bin/git ~/.local/bin/anima-installed
        found=$(anima-installed); packaged=$(command -v git)
        rm ~/.local/bin/git ~/.local/bin/anima-installed
        test "$found" = planted && test "$packaged" = /bin/git
        test "$(pnpm bin -g)" = ~/.local/bin''',
    'Git commits for the agent, not for the person, and a name of the project wins': r'''
        git init -q . && touch a && git add a && git commit -qm one
        test "$(git log -1 --format=%an)" = 'Anima agent'
        if env -u GIT_CONFIG_SYSTEM git commit -q --allow-empty -m person 2>/dev/null; then exit 1; fi
        git config user.name Person && git commit -q --allow-empty -m two
        test "$(git log -1 --format=%an)" = Person''',
    'the note for agents agrees with this image': r'''
        note=/etc/claude-code/CLAUDE.md
        ready=$(sed -n '/^These are ready/,/^$/p' $note | grep -o '`[^`]*`' | tr -d '`')
        test "$(echo "$ready" | wc -l)" -gt 20
        for tool in $ready; do command -v "$tool" >/dev/null || { echo "no $tool"; exit 1; }; done
        for tool in $(sed -n '/^These are not here/p' $note | grep -o '`[^`]*`' | tr -d '`'); do
          if command -v "$tool" >/dev/null; then echo "$tool is here"; exit 1; fi
        done
        test -r /sys/fs/cgroup/memory.max && ! touch /usr/x 2>/dev/null
        python3 -c 'import sys, tomllib
note = open(sys.argv[1]).read()
assert tomllib.load(open("/etc/codex/config.toml", "rb"))["developer_instructions"] == note' $note''',
    'both agents give the note to their model': r'''
        cat > model.py <<'END'
import http.server
class Model(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        open('asked', 'ab').write(self.rfile.read(int(self.headers['content-length'])) + b'\n')
        self.send_response(400); self.end_headers(); self.wfile.write(b'{}')
    def log_message(self, *_): pass
server = http.server.HTTPServer(('127.0.0.1', 0), Model)
open('port', 'w').write(str(server.server_port)); server.serve_forever()
END
        python3 model.py & model=$!; trap 'kill $model' EXIT
        until test -s port; do sleep 0.2; done
        url=http://127.0.0.1:$(cat port)
        # A home of its own: no sign-in of the workspace is used. The stand-in refuses each request.
        export HOME=$PWD
        ANTHROPIC_BASE_URL=$url ANTHROPIC_API_KEY=none timeout 80 claude -p hi >/dev/null 2>&1 || true
        grep -q 'managed workspace of Anima OS' asked; rm asked
        KEY=none timeout 80 codex exec --skip-git-repo-check -c model_provider=x \
          -c "model_providers.x={name='x',base_url='$url',env_key='KEY',wire_api='responses'}" hi >/dev/null 2>&1 || true
        grep -q 'managed workspace of Anima OS' asked''',
    'the browser says why it cannot start with no network': r'''
        if https_proxy=http://127.0.0.1:9 HOME=$PWD chromium --version 2> said; then exit 1; fi
        grep -q 'the download failed' said
        test -z "$(ls .cache/anima-chromium)"''',
}

NETWORK_CHECKS = {
    'the browser runs a page and draws it': r'''
        printf '<title>x</title><p id=p></p><script>p.textContent=6*7+" ready"</script>' > page.html
        chromium --dump-dom "file://$PWD/page.html" 2>/dev/null | grep -q '42 ready'
        chromium --screenshot="$PWD/page.png" "file://$PWD/page.html" 2>/dev/null
        file page.png | grep -q PNG''',
    'npm, pnpm, Bun and uv install programs that are found': r'''
        npm install --silent --global semver@7 && semver 1.2.3
        pnpm add --silent --global nanoid@5 && nanoid
        bun add --silent --global cowsay@1 && cowsay ok
        uv tool install --quiet pycowsay && pycowsay ok''',
}


def check_tools(container, checks=CHECKS):
    for name, script in checks.items():
        begin = time.monotonic()
        result = subprocess.run(
            ['docker', 'exec', '--user=1000:1000', container, '/bin/bash', '-c',
             'set -eu -o pipefail; folder=$(mktemp -d -p "$HOME"); cd "$folder"\n'
             f'{script}\nrm -rf "$folder"'],
            capture_output=True, timeout=180)
        assert result.returncode == 0, (
            name, result.returncode, (result.stdout + result.stderr).decode(errors='replace')[-2048:])
        print(f'Workspace tools: {name} ({time.monotonic() - begin:.1f}s)', flush=True)


if __name__ == '__main__':
    check_tools(sys.argv[1])
    if '--network' in sys.argv[2:]:
        check_tools(sys.argv[1], NETWORK_CHECKS)
