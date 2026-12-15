import type { LayerSpecification } from 'maplibre-gl';

export function worldwideLayers(color: (name: string) => string): LayerSpecification[] {
  const source = 'planet';
  const street = color('--border-strong');
  const text = { 'text-color': color('--text-secondary'), 'text-halo-color': color('--surface-sunken'), 'text-halo-width': 1.5 };
  return [
    { id: 'green', type: 'fill', source, 'source-layer': 'park', minzoom: 7,
      paint: { 'fill-color': color('--status-up'), 'fill-opacity': 0.13 } },
    { id: 'water', type: 'fill', source, 'source-layer': 'water', minzoom: 4,
      paint: { 'fill-color': color('--surface-base') } },
    { id: 'borders', type: 'line', source, 'source-layer': 'boundary', minzoom: 4,
      paint: { 'line-color': street, 'line-opacity': 0.45, 'line-width': 0.8 } },
    { id: 'streets', type: 'line', source, 'source-layer': 'transportation', minzoom: 5,
      layout: { 'line-cap': 'round', 'line-join': 'round' },
      paint: {
        'line-color': street, 'line-opacity': ['interpolate', ['linear'], ['zoom'], 5, 0.3, 13, 0.85],
        'line-width': ['interpolate', ['linear'], ['zoom'], 5, 0.4, 12, 1, 18,
          ['match', ['get', 'class'], ['motorway', 'trunk', 'primary'], 6, ['path', 'track'], 1, 3]],
      } },
    { id: 'buildings', type: 'fill-extrusion', source, 'source-layer': 'building', minzoom: 13.8,
      paint: {
        'fill-extrusion-base': ['interpolate', ['linear'], ['zoom'], 13.8, 0, 16, ['to-number', ['get', 'render_min_height'], 0]],
        'fill-extrusion-height': ['interpolate', ['linear'], ['zoom'], 13.8, 0, 16, ['to-number', ['get', 'render_height'], 5]],
        'fill-extrusion-color': street, 'fill-extrusion-opacity': 0.72,
      } },
    { id: 'cities', type: 'symbol', source, 'source-layer': 'place', minzoom: 4,
      layout: { 'text-field': ['get', 'name'], 'text-font': ['sans-serif'], 'text-size': 13,
        'symbol-sort-key': ['to-number', ['get', 'rank'], 20], 'text-padding': 12 }, paint: text },
    { id: 'street-labels', type: 'symbol', source, 'source-layer': 'transportation_name', minzoom: 13,
      layout: { 'symbol-placement': 'line', 'symbol-spacing': 280, 'text-font': ['sans-serif'],
        'text-field': ['get', 'name'], 'text-size': 12 }, paint: text },
  ];
}
