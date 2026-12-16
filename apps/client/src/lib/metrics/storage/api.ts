import { graphql } from '$lib/hub/generated';
import type { DeviceStorageReportQuery } from '$lib/hub/generated/graphql';

export const REPORT = graphql(`
  query DeviceStorageReport($id: ID!) {
    device(id: $id) {
      storage { report { sampledAt dockerMount folders { path mount bytes } } }
    }
  }
`);

export type Report = NonNullable<DeviceStorageReportQuery['device']>['storage']['report'];

export function allocation(path:string, used:number, size:number, report:Report) {
  const folders = report?.folders.filter(row => row.mount === path && row.bytes != null) ?? [];
  const measured = folders.reduce((sum,row) => sum + (row.bytes ?? 0),0);
  const valid = measured <= used && folders.every(row => Number.isFinite(row.bytes) && (row.bytes ?? -1) >= 0);
  const regions = valid && folders.length ? [
    ...folders.map(row => ({label:row.path,bytes:row.bytes ?? 0})),
    {label:'Unclassified',bytes:used-measured},
  ] : [{label:'Used',bytes:used}];
  return [...regions,{label:'Free',bytes:size-used}].map(part => ({...part,share:part.bytes / size * 100}));
}
