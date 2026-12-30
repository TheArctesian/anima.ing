{ pkgs, daemonPackage, workspaceRoot ? ../.. }:
let
  railpack = import ../packages/railpack-package.nix { inherit pkgs; };
  # Claude Code and Codex, at the versions that Anima reviewed for each of its computers. The files
  # stay as the makers published them: a changed Claude Code program does not start.
  reviewed = builtins.fromJSON (builtins.readFile
    (workspaceRoot + "/crates/daemon-core/src/agents/packages/native.json"));
  agent = name: let
    entry = reviewed."${name}-linux-${if pkgs.stdenv.hostPlatform.isAarch64 then "arm64" else "x64"}";
  in pkgs.runCommand "anima-${name}-${entry.version}" {
    archive = pkgs.fetchurl { url = entry.source; inherit (entry) sha256; };
  } ''
    mkdir -p $out/bin $out/files
    tar xzf $archive -C $out/files --strip-components=1
    program=$(find $out/files -type f -name ${name})
    chmod 0755 "$program"
    ln -s "$program" $out/bin/${name}
  '';
  # The browser is not in the image: its Intel/AMD build is Google Chrome, under the terms of
  # Google, so each workspace gets it from Playwright at the first use. A new version needs both
  # checksums.
  browser = {
    x86_64-linux = {
      url = "https://cdn.playwright.dev/builds/cft/147.0.7727.15/linux64/chrome-headless-shell-linux64.zip";
      sha256 = "cf779cd5486f3fc5a18bea4ac606026a1667ae16efaee15af51bd3ad3ae01092";
      program = "chrome-headless-shell-linux64/chrome-headless-shell";
    };
    aarch64-linux = {
      url = "https://cdn.playwright.dev/dbazure/download/playwright/builds/chromium/1217/chromium-headless-shell-linux-arm64.zip";
      sha256 = "6db7041d8a273093b8f2c7a7338766c6d12abb06cd0253fc91feebb71ecd4635";
      program = "chrome-linux/headless_shell";
    };
  }.${pkgs.stdenv.hostPlatform.system};
  # Chromium cannot make its own sandbox here: the container has no capabilities and refuses new
  # user namespaces. The container is the boundary, so a page runs with the rights of the agent.
  chromium = pkgs.writeShellScriptBin "chromium" ''
    set -eu
    cache=''${XDG_CACHE_HOME:-$HOME/.cache}/anima-chromium
    folder=$cache/${browser.sha256}
    if [ ! -x "$folder/${browser.program}" ]; then
      mkdir -p "$cache"
      part=$(mktemp -d "$cache/part.XXXXXX")
      trap 'rm -rf "$part"' EXIT
      echo 'chromium: the first use downloads the browser (about 115 MB)' >&2
      curl -fsSL --retry 3 -o "$part/browser.zip" ${browser.url} \
        || { echo 'chromium: the download failed; check the network of the workspace' >&2; exit 1; }
      echo "${browser.sha256}  $part/browser.zip" | sha256sum --check --quiet >&2
      unzip -q "$part/browser.zip" -d "$part/browser"
      # Another first use at the same time can be faster; its copy is the same.
      mv -T "$part/browser" "$folder" 2>/dev/null || test -x "$folder/${browser.program}"
      rm -rf "$part"
      trap - EXIT
    fi
    exec "$folder/${browser.program}" --no-sandbox --disable-dev-shm-usage "$@"
  '';
  # Libraries of programs that were not built by Nix: native npm and Python packages, downloaded
  # compilers and browsers. `ld.so` is the loader of the C library that these libraries use.
  libraries = pkgs.buildEnv {
    name = "anima-workspace-libraries";
    pathsToLink = [ "/lib" ];
    ignoreCollisions = true;
    paths = map pkgs.lib.getLib (with pkgs; [
      stdenv.cc.cc zlib openssl alsa-lib at-spi2-atk dbus expat glib libgbm libx11 libxcb
      libxcomposite libxdamage libxext libxfixes libxkbcommon libxrandr nspr nss systemdLibs
    ]);
    postBuild = "ln -s ${pkgs.stdenv.cc.bintools.dynamicLinker} $out/lib/ld.so";
  };
  # The standard loader of those programs. Its default is a folder of the image, so it needs no
  # variable and also works for a program that starts with an empty environment.
  loader = pkgs.nix-ld.overrideAttrs (old: {
    postPatch = (old.postPatch or "") + ''
      substituteInPlace src/main.rs \
        --replace-fail /run/current-system/sw/share/nix-ld/lib /lib/anima-programs
    '';
  });
  # The home folder outlives the image, so what an agent compiles names the standard loader and
  # not the C library of this image.
  linker = pkgs.wrapBintoolsWith {
    bintools = pkgs.binutils-unwrapped;
    extraBuildCommands = "cat ${loader}/nix-support/ldpath > $out/nix-support/dynamic-linker";
  };
  compiler = pkgs.wrapCCWith { cc = pkgs.gcc.cc; bintools = linker; };
  # A Python package with native code gets its C++ library from the program that loads it, and the
  # Python of Nix names none. RPATH, not RUNPATH, because only RPATH applies to those packages.
  python = pkgs.symlinkJoin {
    name = "anima-workspace-python";
    paths = [ pkgs.python3 ];
    nativeBuildInputs = [ pkgs.patchelf ];
    postBuild = ''
      program=$(readlink -f ${pkgs.python3}/bin/python3)
      target=$out/bin/$(basename "$program")
      rm "$target"
      install -m 0755 "$program" "$target"
      patchelf --force-rpath --add-rpath ${libraries}/lib "$target"
      for link in python python3; do ln -sfn "$(basename "$program")" "$out/bin/$link"; done
    '';
  };
  fonts = pkgs.makeFontsConf { fontDirectories = [ pkgs.dejavu_fonts.minimal ]; };
  tools = with pkgs; [
    bashInteractive coreutils findutils gnugrep gnused gawk gitMinimal openssh cacert curl jq ripgrep
    procps socat railpack nodejs python gnutar gzip
    linker compiler gnumake pkg-config
    bun gh pnpm uv
    diffutils fd file less patch sqlite unzip which xz zip
    chromium
  ];
  tree = pkgs.buildEnv {
    name = "anima-workspace-root";
    paths = [ daemonPackage (agent "claude") (agent "codex") ] ++ tools;
    pathsToLink = [ "/bin" "/etc/ssl/certs" ];
  };
  # What an agent must know about this computer. Claude Code reads a file of the system; Codex reads
  # a setting. Each project and person can still add their own instructions.
  note = ./agent-note.md;
  codexSettings = (pkgs.formats.toml { }).generate "anima-codex-settings" {
    developer_instructions = builtins.readFile note;
  };
  extraCommands = ''
    mkdir -p etc/anima etc/claude-code etc/codex etc/fonts home/agent/workspace lib tmp run usr/bin
    ln -s /bin/env usr/bin/env
    chmod 1777 tmp
    printf 'root:x:0:0:root:/root:/bin/bash\nagent:x:1000:1000:Workspace:/home/agent:/bin/bash\n' > etc/passwd
    printf 'root:x:0:\nagent:x:1000:\n' > etc/group
    printf 'hosts: files dns\n' > etc/nsswitch.conf
    ln -s ${fonts} etc/fonts/fonts.conf
    # Without a name Git refuses to commit. Only an agent gets this file (GIT_CONFIG_SYSTEM), so a
    # commit that the person makes in the client never takes this name.
    printf '[user]\n\tname = Anima agent\n\temail = agent@anima.invalid\n' > etc/anima/agent-gitconfig
    ln -s ${note} etc/claude-code/CLAUDE.md
    ln -s ${codexSettings} etc/codex/config.toml
    ln -s ${libraries}/lib lib/anima-programs
    path=$(cat ${loader}/nix-support/ldpath)
    mkdir -p ".$(dirname "$path")"
    ln -s ${loader}/libexec/nix-ld ".$path"
  '';
  environment = [
    "HOME=/home/agent" "USER=agent" "LOGNAME=agent" "SHELL=/bin/bash"
    # /bin is first, so a program that an agent installs cannot take the place of a packaged one.
    "PATH=/bin:/home/agent/.local/bin"
    # npm, pnpm and Bun install programs in ~/.local/bin, as uv does.
    "NPM_CONFIG_PREFIX=/home/agent/.local" "PNPM_HOME=/home/agent/.local"
    "BUN_INSTALL_BIN=/home/agent/.local/bin"
    "GIT_CONFIG_SYSTEM=/etc/anima/agent-gitconfig"
    "TMPDIR=/tmp" "LANG=C.UTF-8"
    "ANIMA_DAEMON_HOME=/home/agent/.config/anima-daemon"
    "ANIMA_MANAGED_OWNER_SOCKET=/run/anima/owner.sock"
    "SSL_CERT_FILE=/etc/ssl/certs/ca-bundle.crt"
    "DISABLE_AUTOUPDATER=1" "FORCE_AUTOUPDATE_PLUGINS=0"
  ];
  # Each part of the image is in the tag: a computer loads an image only when its tag is new.
  tag = builtins.substring 0 24 (builtins.hashString "sha256"
    (builtins.toJSON [ "${tree}" extraCommands environment ]));
# A stream, not a tarball: the system closure holds the store paths once, shared with the host
# and compressed by squashfs, and `docker load` reads the layers from the stream.
in pkgs.dockerTools.streamLayeredImage {
  name = "anima-workspace";
  inherit tag extraCommands;
  contents = [ tree ];
  config = {
    User = "1000:1000";
    WorkingDir = "/home/agent/workspace";
    Env = environment;
    Entrypoint = [ "/bin/anima-daemon" "threads" ];
  };
}
