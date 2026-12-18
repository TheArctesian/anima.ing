import { graphql } from '$lib/hub/generated';
import type { AtlasPlacesQuery } from '$lib/hub/generated/graphql';
import { placement, type Placement } from './placements';

export const AtlasPlaces = graphql(`
  query AtlasPlaces {
    places { id parentId title latitude longitude siteIds }
  }
`);

export const AssignSite = graphql(`
  mutation AssignSite($site: ID!, $place: ID) {
    setSitePlace(site: $site, place: $place) { id }
  }
`);

export type Places = AtlasPlacesQuery['places'];

export function sitePositions(places: Places): Map<string, Placement> {
  const byId = new Map(places.map((place) => [place.id, place]));
  const result = new Map<string, Placement>();
  for (const place of places) {
    let root = place;
    const seen = new Set<string>();
    while (root.parentId != null && !seen.has(root.id)) {
      seen.add(root.id);
      const parent = byId.get(root.parentId);
      if (!parent) break;
      root = parent;
    }
    if (root.parentId != null || root.latitude == null || root.longitude == null) continue;
    const point = placement(place.title.slice(0, 80), root.latitude, root.longitude);
    if (point) for (const id of place.siteIds) result.set(id, point);
  }
  return result;
}

export const CreateAtlasPlace = graphql(`
  mutation CreateAtlasPlace($input: PlaceInput!) {
    createPlace(input: $input) { id parentId title latitude longitude siteIds }
  }
`);

export const ReadDeviceMap = graphql(`
  query ReadDeviceMap {
    deviceMap { deviceId automaticLocation locationStatus expiresAt shareLocation confidence inherited groupName pinName pinLatitude pinLongitude category source observedAt latitude longitude accuracy }
  }
`);

export const EditDeviceGroup = graphql(`
  mutation EditDeviceGroup($deviceIds: [ID!]!, $name: String) {
    setDeviceGroup(deviceIds: $deviceIds, name: $name)
  }
`);

export const EditDevicePlacement = graphql(`
  mutation EditDevicePlacement($deviceId: ID!, $input: DevicePlacementInput) {
    setDevicePlacement(deviceId: $deviceId, input: $input)
  }
`);

export const ClearDevicePins = graphql(`
  mutation ClearDevicePins($deviceIds: [ID!]!) {
    clearDevicePins(deviceIds: $deviceIds)
  }
`);
