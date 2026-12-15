import { worldwideLayers } from './worldwide';
import { asset } from '$app/paths';
import type { LayerSpecification, StyleSpecification } from 'maplibre-gl';

export function globeStyle(host: HTMLElement, online = false): StyleSpecification {
  const style = getComputedStyle(host);
  const color = (name: string): string => style.getPropertyValue(name).trim();
  const sky = color('--surface-sunken');
  const ocean = color('--surface-base');
  const land = color('--surface-overlay');
  const streets = color('--border-strong');
  const buildings = color('--text-tertiary');

  return {
    version: 8,
    projection: { type: 'globe' },
    sky: {
      'sky-color': sky, 'horizon-color': land, 'fog-color': ocean,
      'sky-horizon-blend': 0.42, 'horizon-fog-blend': 0.6, 'fog-ground-blend': 0.2,
      'atmosphere-blend': ['interpolate', ['linear'], ['zoom'], 0, 0.32, 5, 0],
    },
    light: { anchor: 'viewport', position: [1.35, 46, 55], intensity: 0.55 },
    sources: {
      ...(online ? { planet: { type: 'vector' as const, tiles: ['anima-vector://tiles/{z}/{x}/{y}'], minzoom: 4, maxzoom: 14 } } : {}),
      world: { type: 'geojson', data: asset('/atlas/world.json'), maxzoom: 7 },
      regions: { type: 'geojson', data: { type: 'FeatureCollection', features: [] }, maxzoom: 11 },
      neighborhoods: { type: 'geojson', data: { type: 'FeatureCollection', features: [] }, maxzoom: 17 },
    },
    layers: [
      { id: 'ocean', type: 'background', paint: { 'background-color': ocean } },
      { id: 'land', type: 'fill', source: 'world', filter: ['==', ['get', 'kind'], 'land'],
        paint: { 'fill-color': ['interpolate', ['linear'], ['zoom'], 8, land, 15, sky], 'fill-outline-color': ocean } },
      { id: 'grid', type: 'line', source: 'world', maxzoom: 6, filter: ['==', ['get', 'kind'], 'grid'],
        paint: { 'line-color': buildings, 'line-opacity': ['interpolate', ['linear'], ['zoom'], 2, 0.15, 6, 0], 'line-width': 1 } },
      ...(online ? worldwideLayers(color) : [
      ...regionalLayers(ocean, streets),
      { id: 'parks', type: 'fill', source: 'neighborhoods', minzoom: 11, filter: ['==', ['get', 'kind'], 'park'],
        paint: { 'fill-color': color('--status-up'), 'fill-opacity': ['interpolate', ['linear'], ['zoom'], 11, 0, 15, 0.16] } },
      { id: 'water', type: 'fill', source: 'neighborhoods', minzoom: 12, filter: ['==', ['get', 'kind'], 'water'],
        paint: { 'fill-color': ocean, 'fill-opacity': ['interpolate', ['linear'], ['zoom'], 12, 0, 14, 1] } },
      { id: 'streets', type: 'line', source: 'neighborhoods', minzoom: 12,
        filter: ['in', ['get', 'kind'], ['literal', ['road', 'path', 'arterial']]],
        layout: { 'line-cap': 'round', 'line-join': 'round' },
        paint: {
          'line-color': streets,
          'line-opacity': ['interpolate', ['linear'], ['zoom'], 12, 0, 15, ['match', ['get', 'kind'], 'arterial', 0.9, 'road', 0.68, 0.28]],
          'line-width': ['interpolate', ['linear'], ['zoom'], 12, 0.4, 18, ['match', ['get', 'kind'], 'arterial', 4, 'road', 2.8, 1.2]],
        } },
      { id: 'buildings', type: 'fill-extrusion', source: 'neighborhoods', minzoom: 13.8,
        filter: ['==', ['get', 'kind'], 'building'],
        paint: {
          'fill-extrusion-base': ['interpolate', ['linear'], ['zoom'], 13.8, 0, 16, ['get', 'base']],
          'fill-extrusion-height': ['interpolate', ['linear'], ['zoom'], 13.8, 0, 16, ['get', 'height']],
          'fill-extrusion-color': ['interpolate', ['linear'], ['zoom'], 15, land, 19, streets],
          'fill-extrusion-opacity': 0.68,
        } },
      ...labelLayers(color('--text-secondary'), sky),
      ] satisfies LayerSpecification[]),
    ],
  };
}

function regionalLayers(ocean: string, streets: string): LayerSpecification[] {
  return [
    { id: 'regional-water', type: 'fill', source: 'regions', minzoom: 7, filter: ['==', ['get', 'kind'], 'water'],
      paint: { 'fill-color': ocean, 'fill-opacity': ['interpolate', ['linear'], ['zoom'], 7, 0, 9, 1, 13, 1, 15, 0] } },
    { id: 'regional-roads', type: 'line', source: 'regions', minzoom: 7, maxzoom: 15,
      filter: ['==', ['get', 'kind'], 'arterial'],
      layout: { 'line-cap': 'round', 'line-join': 'round' },
      paint: {
        'line-color': streets,
        'line-opacity': ['interpolate', ['linear'], ['zoom'], 7, 0, 9, 0.63, 13, 0.7, 15, 0],
        'line-width': ['interpolate', ['linear'], ['zoom'], 7, 0.35, 14, 2.1],
      } },
  ];
}

function labelLayers(labels: string, sky: string): LayerSpecification[] {
  return [
    { id: 'cities', type: 'symbol', source: 'regions', minzoom: 8, maxzoom: 16, filter: ['==', ['get', 'kind'], 'place'],
      layout: {
        'text-field': ['get', 'name'], 'text-font': ['sans-serif'], 'text-size': 13,
        'symbol-sort-key': ['get', 'rank'], 'text-padding': 9,
      },
      paint: { 'text-color': labels, 'text-halo-color': sky, 'text-halo-width': 1.5,
        'text-opacity': ['interpolate', ['linear'], ['zoom'], 8, 0, 10, 0.9, 14, 0.9, 16, 0] } },
    { id: 'street-labels', type: 'symbol', source: 'neighborhoods', minzoom: 14.8,
      filter: ['==', ['get', 'kind'], 'street-label'],
      layout: {
        'symbol-placement': 'line', 'symbol-spacing': 270, 'text-font': ['sans-serif'],
        'text-field': ['get', 'name'], 'text-size': ['interpolate', ['linear'], ['zoom'], 15, 10, 19, 13],
      },
      paint: { 'text-color': labels, 'text-halo-color': sky, 'text-halo-width': 1.25,
        'text-opacity': ['interpolate', ['linear'], ['zoom'], 14.8, 0, 16.3, 0.87] } },
  ];
}
