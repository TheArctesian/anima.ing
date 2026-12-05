import { storedSort, storeSort, type Choice } from './toolbar';

/** HSE-021: the sort of one list, kept on this computer as the client keeps a view, so it stays when the list reads again. */
export class KeptSort<T extends string> {
  #value = $state() as T;

  constructor(
    private readonly key: string,
    readonly choices: readonly Choice<T>[],
    private readonly storage: Pick<Storage, 'getItem' | 'setItem'> | undefined = globalThis.localStorage,
  ) {
    this.#value = storedSort(storage, key, choices);
  }

  get value(): T {
    return this.#value;
  }

  set value(next: T) {
    this.#value = next;
    storeSort(this.storage, this.key, next);
  }
}
