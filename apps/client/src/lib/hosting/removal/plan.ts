export interface RemovalMember {
  readonly id: string;
  readonly name: string | null;
  readonly observedImage: string | null;
}

export interface RemovalRoute {
  readonly id: string;
  readonly name: string;
}

export interface RemovalPlan {
  readonly containers: readonly RemovalMember[];
  readonly routeReferences: readonly RemovalRoute[];
  readonly routeRead: 'observed' | 'scope_mismatch' | 'unavailable';
}

interface ObservedMember {
  readonly id: string;
  readonly name: string;
  readonly image: string;
  readonly managedApplicationId: string | null;
}

const CONTAINER_ID = /^[0-9a-f]{64}$/u;
const CONTAINER_NAME = /^[A-Za-z0-9][A-Za-z0-9._-]*$/u;
const IMAGE_NAME = /^(?:[A-Za-z0-9][A-Za-z0-9._-]*(?::[0-9]+)?\/)?[A-Za-z0-9][A-Za-z0-9._-]*(?:\/[A-Za-z0-9][A-Za-z0-9._-]*)*(?::[A-Za-z0-9_][A-Za-z0-9._-]*)?(?:@sha256:[0-9a-f]{64})?$/u;

export function observedMembers(rows: readonly ObservedMember[], applicationId: string): readonly RemovalMember[] {
  return rows
    .filter((row) => row.managedApplicationId === applicationId && CONTAINER_ID.test(row.id))
    .map((row) => ({
      id: row.id,
      name: row.name.length <= 255 && CONTAINER_NAME.test(row.name) ? row.name : null,
      observedImage: row.image.length <= 512 && IMAGE_NAME.test(row.image) ? row.image : null,
    }))
    .sort((a, b) => a.id.localeCompare(b.id));
}
