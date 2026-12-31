import { LngLat, Map as MapLibre, Marker, setWorkerUrl, type GeoJSONSource, type LngLatLike, type MapOptions } from 'maplibre-gl';
import 'maplibre-gl/dist/maplibre-gl.css';
import workerUrl from 'maplibre-gl/dist/maplibre-gl-worker.mjs?url';
import { motionPreference } from '$lib/motion/preference';
import { duration } from '$lib/motion/tokens';
import { clearDetail } from './vector';
import { detailSources, detailUrl } from './tiles';
import { globeStyle } from './globe-style';
import type { Facing } from './facing';
import { districtAt } from '../projection';
import type { Placement } from '../placements';

import { dragFrom, dragGain } from './drag';
import { MAX_ZOOM, MIN_ZOOM } from './zoom';

const DEFAULT_BEARING = 12;
/** The side that the world view shows until a device has a place. */
const UNPLACED: Facing = { longitude: -161, latitude: 31 };

/** The width at the start of the map that a panel covers; the style of the map gives it as its scroll padding. */
function covered(element: HTMLElement): number {
  const inset = Number.parseFloat(getComputedStyle(element).scrollPaddingInlineStart);
  // While hidden or at large text sizes the device list can cover the entire map.
  // A camera needs a positive diameter and padding smaller than its viewport.
  return inset > 0 && inset < element.clientWidth ? inset : 0;
}

function overview(element: HTMLElement, centered = false): number {
  // Beside a panel the globe fills the free room, so its edge passes behind the panel.
  const diameter = centered
    ? Math.min(element.clientHeight * 0.94, element.clientWidth * 0.91)
    : Math.min(element.clientHeight * 1.12, (element.clientWidth - covered(element)) * 1.05);
  if (diameter <= 0) return MIN_ZOOM;
  return Math.max(MIN_ZOOM, Math.log2(diameter * Math.PI / 512));
}

function coordinates(place: Placement): LngLatLike {
  return [place.longitude, place.latitude];
}

function pitchAt(zoom: number): number {
  const progress = Math.max(0, Math.min(1, (zoom - 3) / 14));
  return 60 * progress * progress * (3 - 2 * progress);
}

function settings(container: HTMLElement): MapOptions {
  return {
    container,
    style: globeStyle(container),
    center: [UNPLACED.longitude, UNPLACED.latitude],
    zoom: overview(container),
    minZoom: MIN_ZOOM,
    maxZoom: MAX_ZOOM,
    maxPitch: 60,
    bearing: DEFAULT_BEARING,
    zoomSnap: 0,
    renderWorldCopies: false,
    attributionControl: false,
    dragRotate: true,
    touchPitch: false,
  };
}

export class Globe {
  readonly #map: MapLibre;
  readonly #motion = motionPreference();
  readonly #palette: MutationObserver;
  readonly #size: ResizeObserver;
  #online = false;
  #home = UNPLACED;
  /** Whether the globe still shows the world view, so a new place may turn it. */
  #resting = true;
  readonly #loaded = new Set<string>();

  constructor(container: HTMLElement, private readonly centered = false) {
    setWorkerUrl(new URL(workerUrl, location.href).href);
    const options = settings(container);
    let home = overview(container, centered);
    const map = new MapLibre(centered ? { ...options, zoom: home, center: [-22, 34], bearing: 0 } : options);
    this.#map = map;
    let drag: ReturnType<typeof dragFrom> | undefined;
    const start = (): void => {
      const zoom = map.getZoom();
      drag = dragGain(zoom) > 1 ? dragFrom(map.getCenter(), zoom) : undefined;
    };
    const clear = (): void => { drag = undefined; };
    map.on('mousedown', ({ originalEvent }) => { if (originalEvent.button === 0) start(); });
    map.on('touchstart', ({ points }) => { if (points.length === 1) start(); else clear(); });
    map.on('dragstart', () => { this.#resting = false; });
    map.on('dragend', clear);
    map.on('zoomstart', ({ originalEvent }) => { if (originalEvent !== undefined) this.#resting = false; });
    map.on('zoomstart', clear);
    map.setTransformCameraUpdate(({ zoom, center }) => {
      const pitch = pitchAt(zoom);
      if (!drag || !map.dragPan.isActive()) return { pitch };
      const { lng, lat } = drag(center);
      return { pitch, center: new LngLat(lng, lat) };
    });
    map.scrollZoom.setWheelZoomRate(1 / 230);
    map.scrollZoom.setZoomRate(1 / 100);
    map.on('style.load', () => { this.#loadDetail(map.getZoom()); });
    map.on('zoom', () => { this.#loadDetail(map.getZoom()); });
    map.getCanvas().setAttribute('aria-label', '3D map. Drag to rotate or pan. Scroll or pinch to zoom.');
    this.#size = new ResizeObserver(() => {
      if (!container.clientWidth || !container.clientHeight) return;
      const fit = (centered || !map.isMoving()) && Math.abs(map.getZoom() - home) < 0.01;
      home = overview(container, centered);
      map.resize();
      if (fit && Math.abs(map.getZoom() - home) > 0.01) map.setZoom(home);
      map.setPadding(this.#padding());
      // A resize stops a turn that is under way, so the world view goes to its side at once.
      if (this.#resting && (!centered || this.#home !== UNPLACED)) map.jumpTo({ center: [this.#home.longitude, this.#home.latitude], zoom: home });
    });
    this.#size.observe(container);
    this.#palette = new MutationObserver(() => {
      this.#loaded.clear();
      map.setStyle(globeStyle(container, this.#online), { diff: false });
    });
    this.#palette.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-palette'] });
    map.setPadding(this.#padding());
  }

  worldwide(enabled: boolean): void {
    if (enabled === this.#online) return;
    this.#online = enabled;
    if (!enabled) clearDetail();
    this.#loaded.clear();
    this.#map.setStyle(globeStyle(this.#map.getContainer(), enabled), { diff: false });
  }

  #loadDetail(zoom: number): void {
    if (this.#online) return;
    for (const [name, detail] of Object.entries(detailSources)) {
      if (zoom < detail.zoom || this.#loaded.has(name)) continue;
      const source = this.#map.getSource<GeoJSONSource>(name);
      if (source === undefined) continue;
      this.#loaded.add(name);
      source.setData(detailUrl(detail.path));
    }
  }

  #padding() {
    return { left: this.centered ? 0 : covered(this.#map.getContainer()), top: 0, right: 0, bottom: 0 };
  }

  #duration(ms: number): number {
    return this.#motion.reduced ? duration.instant : ms;
  }

  observe(changed: (zoom: number) => void, failure: (online: boolean) => void): void {
    const update = (): void => { changed(this.#map.getZoom()); };
    this.#map.on('load', update);
    this.#map.on('zoom', update);
    this.#map.on('webglcontextlost', () => { failure(false); });
    this.#map.on('error', () => { failure(this.#online); });
    update();
  }

  pick(choose: (latitude: number, longitude: number) => void): () => void {
    this.#map.getCanvas().classList.add('atlas-picking');
    const subscription = this.#map.on('click', ({ lngLat }) => {
      const { lat, lng } = lngLat.wrap();
      choose(Number(lat.toFixed(5)), Number(lng.toFixed(5)));
    });
    return () => {
      subscription.unsubscribe();
      this.#map.getCanvas().classList.remove('atlas-picking');
    };
  }

  marker(element: HTMLElement, place: Placement): () => void {
    const marker = new Marker({ element, opacityWhenCovered: 0, subpixelPositioning: true })
      .setLngLat(coordinates(place))
      .addTo(this.#map);
    return () => { marker.remove(); };
  }

  /** Turns the world view to a side; a map that the operator has moved stays where it is. */
  face(side: Facing | null): void {
    const next = side ?? UNPLACED;
    if (next.longitude === this.#home.longitude && next.latitude === this.#home.latitude) return;
    this.#home = next;
    if (this.#resting) this.#map.easeTo({ center: [next.longitude, next.latitude], duration: this.#duration(duration.base * 3) });
  }

  focus(place: Placement, multipleSites = false): void {
    this.#resting = false;
    const zoom = this.centered ? 3.5 : place.approximate || !this.#online && districtAt(place) === null ? 6 : multipleSites ? 15.2 : 17.35;
    if (Math.abs(this.#map.getZoom() - zoom) < 3) {
      this.#map.easeTo({ center: coordinates(place), zoom, duration: this.#duration(duration.base * 3) });
      return;
    }
    this.#map.flyTo({
      center: coordinates(place), zoom,
      duration: this.#duration(duration.highlight + duration.base * 3),
    });
  }

  reset(): void {
    this.#resting = true;
    this.#map.flyTo({
      center: this.centered ? [-22, 34] : [this.#home.longitude, this.#home.latitude], zoom: overview(this.#map.getContainer(), this.centered), pitch: 0, bearing: this.centered ? 0 : DEFAULT_BEARING,
      duration: this.#duration(duration.highlight + duration.base * 3),
    });
  }

  zoomBy(delta: number): void {
    this.#resting = false;
    this.#map.zoomTo(this.#map.getZoom() + delta, { duration: this.#duration(duration.base) });
  }

  dispose(): void {
    this.#palette.disconnect();
    this.#size.disconnect();
    this.#map.remove();
  }
}
