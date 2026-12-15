// MapLibre proposes cumulative camera positions during a drag. Track the last
// proposal separately so the extra distance does not compound with frame rate.
interface Center { lng: number; lat: number }

export function dragGain(zoom: number): number {
  const t = Math.max(0, Math.min(1, (zoom - 3) / 11));
  return 1 + 0.5 * (1 - t * t * (3 - 2 * t));
}

export function dragFrom(start: Center, zoom: number): (next: Center) => Center {
  const gain = dragGain(zoom);
  let previous = start;
  let lng = start.lng;
  let lat = start.lat;
  return (next) => {
    const delta = ((next.lng - previous.lng + 540) % 360) - 180;
    lng = ((lng + gain * delta + 540) % 360) - 180;
    lat = Math.max(-85, Math.min(85, lat + gain * (next.lat - previous.lat)));
    previous = next;
    return { lng, lat };
  };
}
