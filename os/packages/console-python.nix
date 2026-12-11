{ pkgs }:
let
  packages = pkgs.python3Packages;
  # The generator is needed to compile bindings, not to import them at runtime.
  shiboken = packages.shiboken6.overrideAttrs (old: {
    # Qt's regexp JIT misgenerates snippets under x86 emulation on ARM hosts.
    # Use the interpreter while generating bindings; runtime Qt is unchanged.
    QT_ENABLE_REGEXP_JIT = "0";
    nativeBuildInputs = old.nativeBuildInputs ++ old.propagatedNativeBuildInputs;
    propagatedNativeBuildInputs = [];
  });
  pyside = (packages.pyside6.override { shiboken6 = shiboken; }).overrideAttrs (old: {
    QT_ENABLE_REGEXP_JIT = "0";
    nativeBuildInputs = old.nativeBuildInputs ++ [ packages.shiboken6-generator ];
    # Bind only the Qt modules that the console uses (Core, Gui, Widgets, Network, DBus, Test,
    # WebChannel, WebEngineCore and WebEngineWidgets) and the ones that they load. PySide skips a
    # module that it cannot find, so 3D, multimedia, speech and the others leave the closure.
    # The Python packages are the ones that nixpkgs marks required: `setup.py egg_info` imports them.
    buildInputs = [ packages.ninja packages.packaging packages.setuptools ]
      ++ (with pkgs.qt6; [ qtbase qtdeclarative qtsvg qtwebchannel qtwebengine ]);
  });
in
# Refresh transitive Python module metadata after changing Shiboken.
(pkgs.python3.withPackages (_: [ (packages.toPythonModule pyside) packages.qrcode ])).overrideAttrs (_: {
  disallowedRequisites = [ packages.shiboken6-generator ];
})
