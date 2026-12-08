"""Physical attachment to the persistent console; blanking stays on this display."""
import json
import os
from pathlib import Path
import signal
import socket
import sys
from PySide6.QtCore import QSocketNotifier, QTimer
from PySide6.QtNetwork import QLocalServer
from PySide6.QtWidgets import QApplication
from screen import ScreenOff
from physical_viewer import PhysicalViewer

# The console reads both through physical_record.py; the physical package holds only this file,
# physical_viewer.py and screen.py.
SOCKET = '/run/anima-console/physical.sock'
RECORD = Path('/run/anima-console/physical.json')

# systemd removes /run/anima-console when the shared display restarts; look for that this often.
SOCKET_CHECK_MS = 2000


def write_record(values):
    """Replace the record in one step, readable only by its owner."""
    temporary = RECORD.with_suffix('.pending')
    descriptor = os.open(temporary, os.O_WRONLY | os.O_CREAT | os.O_TRUNC | os.O_NOFOLLOW, 0o600)
    with os.fdopen(descriptor, 'w') as target:
        target.write(json.dumps(values))
    temporary.replace(RECORD)


def inode(path):
    try:
        return os.stat(path).st_ino
    except OSError:
        return None


class Endpoint:
    """The blanking socket and the attachment record, made again when their folder is new."""

    def __init__(self, server, viewer):
        self.server = server
        self.viewer = viewer
        self.socket = None
        self.boot = Path('/proc/sys/kernel/random/boot_id').read_text().strip()

    def listen(self):
        self.server.close()
        QLocalServer.removeServer(SOCKET)
        if not self.server.listen(SOCKET):
            self.socket = None
            return False
        self.socket = inode(SOCKET)
        self.publish()
        return True

    def publish(self, *_):
        attachment = {key: os.environ.get(key, '') for key in ('DISPLAY', 'XAUTHORITY')}
        attachment.update(pid=os.getpid(), bootId=self.boot, attachment=self.viewer.attachment)
        try:
            write_record(attachment)
        except OSError:
            # The folder is gone for a moment while the display restarts; check() tries again.
            self.socket = None

    def check(self):
        if self.socket is None or inode(SOCKET) != self.socket or not RECORD.exists():
            self.listen()

    def close(self):
        self.server.close()
        QLocalServer.removeServer(SOCKET)
        RECORD.unlink(missing_ok=True)


def stop_on_terminate(app):
    """Quit through Qt on SIGTERM, so the viewer stops before the session ends."""
    reader, writer = socket.socketpair()
    reader.setblocking(False)
    writer.setblocking(False)
    signal.set_wakeup_fd(writer.fileno())
    signal.signal(signal.SIGTERM, lambda *_: None)
    signal.signal(signal.SIGINT, lambda *_: None)
    notifier = QSocketNotifier(reader.fileno(), QSocketNotifier.Type.Read, app)

    def woken():
        try:
            reader.recv(64)
        except OSError:
            pass
        app.quit()

    notifier.activated.connect(woken)
    return reader, writer, notifier


def main():
    app = QApplication(sys.argv)
    app.setQuitOnLastWindowClosed(False)
    wakeup = stop_on_terminate(app)
    blanker = ScreenOff(app)
    server = QLocalServer(app)
    server.setSocketOptions(QLocalServer.SocketOption.UserAccessOption)
    os.umask(0o077)

    def receive():
        while server.hasPendingConnections():
            peer = server.nextPendingConnection()
            peer.readyRead.connect(lambda peer=peer: consume(peer))
            peer.disconnected.connect(peer.deleteLater)
            QTimer.singleShot(1000, peer.disconnectFromServer)

    def consume(peer):
        data = (peer.property('request') or b'') + bytes(peer.readAll())
        if len(data) > 16:
            peer.disconnectFromServer()
        elif b'\n' in data:
            if data == b'blank\n':
                blanker.blank()
            peer.disconnectFromServer()
        else:
            peer.setProperty('request', data)

    server.newConnection.connect(receive)
    viewer = PhysicalViewer(app)
    # Display manager owns exactly one physical attachment for the admin session.
    endpoint = Endpoint(server, viewer)
    if not endpoint.listen():
        viewer.close()
        return 1
    viewer.attached.connect(endpoint.publish)
    watch = QTimer(app)
    watch.timeout.connect(endpoint.check)
    watch.start(SOCKET_CHECK_MS)

    def close():
        watch.stop()
        viewer.close()
        endpoint.close()

    app.aboutToQuit.connect(close)
    result = app.exec()
    del wakeup
    return result


if __name__ == '__main__':
    sys.exit(main())
