"""Follow the size of the panel at run time: the viewer sizes the shared display after the console starts.

The shared display starts at its headless size, and the physical viewer then gives it the size
of the panel, and again after each rotation. A scale fixed when the console starts would stay at
one, so the console zooms its pages and scales its native windows each time the size changes.
"""
from PySide6.QtCore import QObject, Signal
from PySide6.QtWidgets import QWidget
from scale import scale_for, scaled_pixels


class PanelScale(QObject):
    """The zoom for Qt logical pixels of the primary screen; `changed` gives each new value."""

    changed = Signal(float)

    def __init__(self, app):
        super().__init__(app)
        self.app = app
        self.value = 1.0
        self.watched = set()
        app.primaryScreenChanged.connect(self.watch)
        app.screenAdded.connect(self.watch)
        self.watch(app.primaryScreen())

    def watch(self, screen):
        if screen is not None and screen not in self.watched:
            self.watched.add(screen)
            screen.geometryChanged.connect(self.update)
            screen.destroyed.connect(lambda *_, screen=screen: self.watched.discard(screen))
        self.update()

    def update(self, *_):
        screen = self.app.primaryScreen()
        if screen is None:
            return
        ratio = screen.devicePixelRatio() or 1
        geometry = screen.geometry()
        value = scale_for(geometry.width() * ratio, geometry.height() * ratio) / ratio
        if value != self.value:
            self.value = value
            self.changed.emit(value)


def apply_style_scale(root, scale):
    """Scale the pixel lengths of the style sheets of a window and its children."""
    # Only sheets with pixel lengths are kept and replaced; a widget that sets its own
    # colours at run time (the remote connection count) keeps them.
    for widget in (root, *root.findChildren(QWidget)):
        base = widget.property('animaBaseStyle')
        if base is None:
            base = widget.styleSheet()
            if 'px' not in base:
                continue
            widget.setProperty('animaBaseStyle', base)
        widget.setStyleSheet(scaled_pixels(base, scale))
