"""Observe input on the shared display, including keys typed into the embedded terminal.

The X server counts input from the physical viewer and from each remote viewer; `xprintidle`
reads that count. The probe never blocks the interface: one probe runs at a time, and a probe
that does not answer in time is stopped. A probe that fails reports nothing, so the time since
the last observed input keeps growing and the console locks.
"""
import os
import time
from PySide6.QtCore import QEvent, QObject, QProcess, QTimer, Signal

XPRINTIDLE = 'xprintidle'
PROBE_INTERVAL_MS = 15000
PROBE_DEADLINE_MS = 3000
INPUT = (QEvent.Type.KeyPress, QEvent.Type.MouseButtonPress, QEvent.Type.Wheel, QEvent.Type.TouchBegin)


def idle_seconds(output):
    """Seconds since the last input from the probe's output, or None when it is not a count."""
    text = output.strip()
    if not text.isdigit() or len(text) > 12:
        return None
    return int(text) / 1000


class InputIdle(QObject):
    """Emit `observed(seconds)` with the time since the last input on the display."""

    observed = Signal(float)

    def __init__(self, parent=None, program=XPRINTIDLE, clock=time.monotonic):
        super().__init__(parent)
        self.program = program
        self.clock = clock
        self.probe = None
        self.last_event = None
        self.timer = QTimer(self)
        self.timer.setInterval(PROBE_INTERVAL_MS)
        self.timer.timeout.connect(self.measure)

    def start(self):
        self.timer.start()

    def stop(self):
        self.timer.stop()
        probe, self.probe = self.probe, None
        if probe is not None:
            probe.kill()

    def measure(self):
        if self.probe is not None:
            return
        probe = QProcess(self)
        self.probe = probe
        probe.setStandardErrorFile(os.devnull)
        deadline = QTimer(probe)
        deadline.setSingleShot(True)
        deadline.timeout.connect(probe.kill)
        probe.finished.connect(lambda code, status: self.finished(probe, code, status))
        probe.errorOccurred.connect(lambda error: self.failed(probe, error))
        deadline.start(PROBE_DEADLINE_MS)
        probe.start(self.program, [])

    def finished(self, probe, code, status):
        output = bytes(probe.readAllStandardOutput()).decode('ascii', 'replace')
        self.release(probe)
        seconds = idle_seconds(output) if status == QProcess.ExitStatus.NormalExit and code == 0 else None
        if seconds is not None:
            self.observed.emit(seconds)

    def failed(self, probe, error):
        if error == QProcess.ProcessError.FailedToStart:
            self.release(probe)

    def release(self, probe):
        if self.probe is probe:
            self.probe = None
        probe.deleteLater()

    def eventFilter(self, watched, event):
        # Input to the console's own windows counts at once, at most once a second.
        if event.type() in INPUT:
            now = self.clock()
            if self.last_event is None or now - self.last_event >= 1:
                self.last_event = now
                self.observed.emit(0.0)
        return False
