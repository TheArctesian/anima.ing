"""The virtual console requests physical blanking without covering its framebuffer."""
from PySide6.QtCore import QObject, QTimer
from PySide6.QtNetwork import QLocalSocket
from physical_record import SOCKET


class PhysicalScreenOff(QObject):
    def blank(self):
        peer = QLocalSocket(self)
        peer.connected.connect(lambda: peer.write(b'blank\n'))
        peer.disconnected.connect(peer.deleteLater)
        peer.errorOccurred.connect(lambda *_: peer.deleteLater())
        QTimer.singleShot(1500, peer.disconnectFromServer)
        peer.connectToServer(SOCKET)
