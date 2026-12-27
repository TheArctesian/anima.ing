"""Check the packaged tools of a running workspace container, with no network."""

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
        test "$(./foreign)" = foreign''',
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
        test "$found" = planted && test "$packaged" = /bin/git''',
    'Git commits, and a name of the project wins': r'''
        git init -q . && touch a && git add a && git commit -qm one
        test "$(git log -1 --format=%an)" = 'Anima agent'
        git config user.name Person && git commit -q --allow-empty -m two
        test "$(git log -1 --format=%an)" = Person''',
    'the browser runs a page and draws it': r'''
        printf '<title>x</title><p id=p></p><script>p.textContent=6*7+" ready"</script>' > page.html
        chromium --dump-dom "file://$PWD/page.html" 2>/dev/null | grep -q '42 ready'
        chromium --screenshot="$PWD/page.png" "file://$PWD/page.html" 2>/dev/null
        file page.png | grep -q PNG''',
}


def check_tools(container):
    for name, script in CHECKS.items():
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
