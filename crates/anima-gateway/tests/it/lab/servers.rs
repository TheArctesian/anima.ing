//! The servers of the lab, as `tests/lab/lab.sh` starts them: where each listens, how it signs
//! in, and how a test looks at its desktop from inside the container.

/// How a test reads the desktop of a server from inside its container.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Desktop {
    /// An X display; the text sets `DISPLAY` (and `XAUTHORITY`) for a shell.
    X11(&'static str),
    /// A sway session, by the name of its runtime folder in `start.sh`.
    Wayland(&'static str),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Server {
    /// For the results: the program, its version and its set-up.
    pub(crate) name: &'static str,
    pub(crate) container: &'static str,
    /// Inside the container; the engine publishes it on a port of its own choice.
    pub(crate) port: u16,
    pub(crate) rdp: bool,
    pub(crate) desktop: Desktop,
    pub(crate) username: Option<&'static str>,
    pub(crate) password: Option<&'static str>,
    /// The file in the container with the SHA-256 of the certificate that the session pins.
    pub(crate) pin: Option<&'static str>,
    /// Where the server writes the text it was sent, because the clipboard of its desktop
    /// cannot be read: x11vnc keeps the text to itself until a program pastes it.
    pub(crate) paste_log: Option<&'static str>,
    /// Whether a program in the container can change the size of the desktop.
    pub(crate) resizes: bool,
}

/// The display of an xrdp session is the newest that sesman started, owned by the test account.
const XRDP_DISPLAY: &str = "export DISPLAY=:$(ls /tmp/.X11-unix | sed -n 's/^X//p' | sort -n | tail -n 1) XAUTHORITY=/home/user/.Xauthority";

pub(crate) const XRDP: Server = Server {
    name: "xrdp 0.9.21",
    container: "anima-lab-rdp-server",
    port: 3389,
    rdp: true,
    desktop: Desktop::X11(XRDP_DISPLAY),
    username: Some("user"),
    password: Some("123"),
    pin: Some("/fingerprint"),
    paste_log: None,
    resizes: true,
};

pub(crate) const TIGERVNC: Server = Server {
    name: "TigerVNC 1.12, VNC password",
    container: "anima-lab-vnc-server",
    port: 5900,
    rdp: false,
    desktop: Desktop::X11("export DISPLAY=:0"),
    username: None,
    password: Some("secret12"),
    pin: None,
    paste_log: None,
    resizes: true,
};

/// A server of the compatibility lab: `TigerVNC` 1.15 on display `:N` and port `5900 + N`.
const COMPAT: Server = Server {
    name: "TigerVNC 1.15",
    container: "anima-lab-compat-lab",
    port: 5901,
    rdp: false,
    desktop: Desktop::X11("export DISPLAY=:1"),
    username: None,
    password: Some("secret12"),
    pin: None,
    paste_log: None,
    resizes: true,
};

/// The account of the servers that ask for a user name.
const DEMO: (Option<&str>, Option<&str>) = (Some("demo"), Some("demo-secret"));
const LAB_PIN: Option<&str> = Some("/lab/tls-fingerprint");

pub(crate) const TIGERVNC_PASSWORD: Server = COMPAT;

pub(crate) const TIGERVNC_AS_INSTALLED: Server = Server {
    name: "TigerVNC 1.15, as installed",
    port: 5902,
    desktop: Desktop::X11("export DISPLAY=:2"),
    ..COMPAT
};

pub(crate) const TIGERVNC_TLS_PASSWORD: Server = Server {
    name: "TigerVNC 1.15, TLS and a VNC password (X509Vnc)",
    port: 5903,
    desktop: Desktop::X11("export DISPLAY=:3"),
    pin: LAB_PIN,
    ..COMPAT
};

pub(crate) const TIGERVNC_TLS_PLAIN: Server = Server {
    name: "TigerVNC 1.15, TLS and a user name (X509Plain)",
    port: 5904,
    desktop: Desktop::X11("export DISPLAY=:4"),
    username: DEMO.0,
    password: DEMO.1,
    pin: LAB_PIN,
    ..COMPAT
};

pub(crate) const TIGERVNC_RSA_AES: Server = Server {
    name: "TigerVNC 1.15, RSA-AES (RA2)",
    port: 5905,
    desktop: Desktop::X11("export DISPLAY=:5"),
    ..COMPAT
};

pub(crate) const TIGERVNC_RSA_AES_256: Server = Server {
    name: "TigerVNC 1.15, RSA-AES-256 and a user name (RA2_256)",
    port: 5906,
    desktop: Desktop::X11("export DISPLAY=:6"),
    username: DEMO.0,
    password: DEMO.1,
    ..COMPAT
};

pub(crate) const TIGERVNC_RSA_AES_SIGN_IN_ONLY: Server = Server {
    name: "TigerVNC 1.15, RSA-AES for the sign-in only (RA2ne)",
    port: 5907,
    desktop: Desktop::X11("export DISPLAY=:7"),
    ..COMPAT
};

pub(crate) const TIGERVNC_NONE: Server = Server {
    name: "TigerVNC 1.15, no sign-in",
    port: 5908,
    desktop: Desktop::X11("export DISPLAY=:8"),
    password: None,
    ..COMPAT
};

pub(crate) const X11VNC: Server = Server {
    name: "x11vnc 0.9.17, VNC password",
    port: 5911,
    desktop: Desktop::X11("export DISPLAY=:11"),
    paste_log: Some("/lab/x11vnc-11.log"),
    resizes: false,
    ..COMPAT
};

pub(crate) const X11VNC_TLS: Server = Server {
    name: "x11vnc 0.9.17, TLS and a VNC password",
    port: 5912,
    desktop: Desktop::X11("export DISPLAY=:12"),
    pin: LAB_PIN,
    paste_log: Some("/lab/x11vnc-12.log"),
    resizes: false,
    ..COMPAT
};

pub(crate) const WAYVNC: Server = Server {
    name: "wayvnc 0.9.1, no sign-in",
    port: 5921,
    desktop: Desktop::Wayland("open"),
    password: None,
    ..COMPAT
};

pub(crate) const WAYVNC_AS_ON_A_PI: Server = Server {
    name: "wayvnc 0.9.1, as Raspberry Pi OS sets it up",
    port: 5922,
    desktop: Desktop::Wayland("pi"),
    username: DEMO.0,
    password: DEMO.1,
    pin: LAB_PIN,
    ..COMPAT
};
