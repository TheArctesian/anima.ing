/** Viewport pixels, for `position: fixed`. */
export interface Placement {
  readonly left: number;
  readonly top: number;
}

interface Size {
  readonly width: number;
  readonly height: number;
}

/** Under the end of the control, or over it when the room below is too small. `room` ends where the phone bar starts. */
export function placeAtEnd(control: Pick<DOMRectReadOnly, 'top' | 'bottom' | 'right'>, menu: Size, room: Size, space: number): Placement {
  const left = Math.max(space, Math.min(control.right, room.width - space) - menu.width);
  const below = control.bottom + menu.height + space <= room.height;
  return { left, top: below ? control.bottom : Math.max(space, control.top - menu.height) };
}
