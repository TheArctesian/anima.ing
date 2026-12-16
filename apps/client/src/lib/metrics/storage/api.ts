import { graphql } from '$lib/hub/generated';
import type { DeviceStorageReportQuery } from '$lib/hub/generated/graphql';

export const REPORT = graphql(`
  query DeviceStorageReport($id: ID!) {
    device(id: $id) {
      storage { folderIds savedFolderIds folderPaths report { sampledAt dockerMount folders { id path mount bytes } } }
    }
  }
`);

export const BROWSE = graphql(`
  query BrowseStorageFolders($id: ID!, $parent: String, $offset: Int!) {
    device(id: $id) {
      storageDirectory(parentId: $parent, offset: $offset) {
        path more children { id path }
      }
    }
  }
`);

export const SAVE_FOLDERS = graphql(`
  mutation SaveStorageFolders($deviceId: ID!, $folderIds: [String!]) {
    setStorageFolders(deviceId: $deviceId, folderIds: $folderIds)
  }
`);

export type Report = NonNullable<DeviceStorageReportQuery['device']>['storage']['report'];

export function mountKey(path:string) {
  return /^[A-Za-z]:\\$/u.test(path) ? '/' + path.slice(0,2) : path;
}

export function allocation(path:string, used:number, size:number, report:Report) {
  const folders = report?.folders.filter(row => row.mount === mountKey(path) && row.bytes != null) ?? [];
  const measured = folders.reduce((sum,row) => sum + (row.bytes ?? 0),0);
  const valid = measured <= used && folders.every(row => Number.isFinite(row.bytes) && (row.bytes ?? -1) >= 0);
  const regions = valid && folders.length ? [
    ...folders.map(row => ({label:row.path,bytes:row.bytes ?? 0})),
    {label:'Unclassified',bytes:used-measured},
  ] : [{label:'Used',bytes:used}];
  return [...regions,{label:'Free',bytes:size-used}].map(part => ({...part,share:part.bytes / size * 100}));
}
