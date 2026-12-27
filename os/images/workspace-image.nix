{ pkgs, daemonPackage }:
let
  railpack = import ../packages/railpack-package.nix { inherit pkgs; };
  # Only the headless shell: a full Chromium adds about 330 MB to the compressed ISO.
  browsers = pkgs.playwright-driver.selectBrowsers {
    withChromium = false; withFirefox = false; withWebkit = false; withFfmpeg = false;
  };
  # Chromium cannot make its own sandbox here: the container has no capabilities and refuses new
  # user namespaces. The container is the boundary, so a page runs with the rights of the agent.
  chromium = pkgs.writeShellScriptBin "chromium" ''
    shopt -s nullglob
    shell=(${browsers}/chromium_headless_shell-*/*/{chrome-headless-shell,headless_shell})
    exec "''${shell[0]}" --no-sandbox --disable-dev-shm-usage "$@"
  '';
  # Libraries of programs that were not built by Nix: native npm and Python packages, downloaded
  # compilers and the browser that Playwright downloads for a project.
  libraries = pkgs.lib.makeLibraryPath (with pkgs; [
    stdenv.cc.cc zlib openssl alsa-lib at-spi2-atk dbus expat glib libgbm libx11 libxcb
    libxcomposite libxdamage libxext libxfixes libxkbcommon libxrandr nspr nss systemdLibs
  ]);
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
      patchelf --force-rpath --add-rpath ${libraries} "$target"
      for link in python python3; do ln -sfn "$(basename "$program")" "$out/bin/$link"; done
    '';
  };
  fonts = pkgs.makeFontsConf { fontDirectories = [ pkgs.dejavu_fonts.minimal ]; };
  tools = with pkgs; [
    bashInteractive coreutils findutils gnugrep gnused gawk gitMinimal openssh cacert curl jq ripgrep
    procps socat railpack codex claude-code nodejs python gnutar gzip
    binutils gcc gnumake pkg-config
    bun gh pnpm uv
    diffutils fd file less patch sqlite unzip which xz zip
    chromium
  ];
  tree = pkgs.buildEnv {
    name = "anima-workspace-root";
    paths = [ daemonPackage ] ++ tools;
    pathsToLink = [ "/bin" "/etc/ssl/certs" ];
  };
  tag = builtins.substring 0 24 (builtins.hashString "sha256" (toString tree));
# A stream, not a tarball: the system closure holds the store paths once, shared with the host
# and compressed by squashfs, and `docker load` reads the layers from the stream.
in pkgs.dockerTools.streamLayeredImage {
  name = "anima-workspace";
  inherit tag;
  contents = [ tree ];
  extraCommands = ''
    mkdir -p etc/fonts home/agent/workspace tmp run usr/bin
    ln -s /bin/env usr/bin/env
    chmod 1777 tmp
    printf 'root:x:0:0:root:/root:/bin/bash\nagent:x:1000:1000:Workspace:/home/agent:/bin/bash\n' > etc/passwd
    printf 'root:x:0:\nagent:x:1000:\n' > etc/group
    printf 'hosts: files dns\n' > etc/nsswitch.conf
    ln -s ${fonts} etc/fonts/fonts.conf
    # Without a name Git refuses to commit. A name of the person or of the project replaces it.
    printf '[user]\n\tname = Anima agent\n\temail = agent@anima.invalid\n' > etc/gitconfig
    loader=$(cat ${pkgs.nix-ld}/nix-support/ldpath)
    mkdir -p ".$(dirname "$loader")"
    ln -s ${pkgs.nix-ld}/libexec/nix-ld ".$loader"
  '';
  config = {
    User = "1000:1000";
    WorkingDir = "/home/agent/workspace";
    Env = [
      "HOME=/home/agent" "USER=agent" "LOGNAME=agent" "SHELL=/bin/bash"
      # /bin is first, so a program that an agent installs cannot take the place of a packaged one.
      "PATH=/bin:/home/agent/.local/bin" "NPM_CONFIG_PREFIX=/home/agent/.local"
      "NIX_LD=${pkgs.lib.fileContents "${pkgs.stdenv.cc}/nix-support/dynamic-linker"}"
      "NIX_LD_LIBRARY_PATH=${libraries}"
      "TMPDIR=/tmp" "LANG=C.UTF-8"
      "ANIMA_DAEMON_HOME=/home/agent/.config/anima-daemon"
      "ANIMA_MANAGED_OWNER_SOCKET=/run/anima/owner.sock"
      "SSL_CERT_FILE=/etc/ssl/certs/ca-bundle.crt"
      "DISABLE_AUTOUPDATER=1" "FORCE_AUTOUPDATE_PLUGINS=0"
    ];
    Entrypoint = [ "/bin/anima-daemon" "threads" ];
  };
}
