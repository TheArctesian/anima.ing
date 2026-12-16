import type { Copy, CopyStore } from './copy';

const DATABASE = 'anima-recent';
const COPIES = 'copies';
const BY_AGE = 'at';

function settled<T>(request: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error ?? new Error('The copy store refused the request.'));
  });
}

function finished(transaction: IDBTransaction): Promise<void> {
  return new Promise((resolve, reject) => {
    transaction.oncomplete = () => resolve();
    transaction.onerror = () => reject(transaction.error ?? new Error('The copy store refused the change.'));
    transaction.onabort = () => reject(transaction.error ?? new Error('The copy store stopped the change.'));
  });
}

/** `lost` hears when the web view closes the connection. */
async function open(factory: IDBFactory, name: string, lost: () => void): Promise<IDBDatabase> {
  const request = factory.open(name, 1);
  request.onupgradeneeded = () => {
    request.result.createObjectStore(COPIES, { keyPath: 'key' }).createIndex(BY_AGE, 'at');
  };
  const database = await settled(request);
  database.onclose = lost;
  database.onversionchange = () => {
    database.close();
    lost();
  };
  return database;
}

/** Runs in the transaction of the write, so the two succeed or fail together. */
function dropOldest(copies: IDBObjectStore, most: number): void {
  const count = copies.count();
  count.onsuccess = () => {
    let extra = count.result - most;
    if (extra <= 0) return;
    const oldest = copies.index(BY_AGE).openKeyCursor();
    oldest.onsuccess = () => {
      const cursor = oldest.result;
      if (cursor === null || extra <= 0) return;
      copies.delete(cursor.primaryKey);
      extra -= 1;
      cursor.continue();
    };
  };
}

/** One IndexedDB database on this computer (FND-007). */
export function indexedCopyStore(factory: IDBFactory): CopyStore {
  return indexedRecords<Copy>(factory, DATABASE);
}

export function indexedRecords<T extends { key: string; at: number }>(factory: IDBFactory, name: string) {
  let database: Promise<IDBDatabase> | undefined;
  const forget = () => {
    database = undefined;
  };
  /** A database that failed to open or lost its connection opens again on the next call. */
  const begin = async (mode: IDBTransactionMode): Promise<IDBTransaction> => {
    database ??= open(factory, name, forget);
    try {
      return (await database).transaction(COPIES, mode);
    } catch (reason) {
      forget();
      throw reason;
    }
  };
  const change = async (work: (copies: IDBObjectStore) => void): Promise<void> => {
    const transaction = await begin('readwrite');
    work(transaction.objectStore(COPIES));
    await finished(transaction);
  };
  return {
    async read(key: string) {
      const copies = (await begin('readonly')).objectStore(COPIES);
      return settled(copies.get(key) as IDBRequest<T | undefined>);
    },
    write: (copy: T, most: number) =>
      change((copies) => {
        copies.put(copy);
        dropOldest(copies, most);
      }),
    remove: (key: string) => change((copies) => void copies.delete(key)),
    clear: () => change((copies) => void copies.clear()),
  };
}
