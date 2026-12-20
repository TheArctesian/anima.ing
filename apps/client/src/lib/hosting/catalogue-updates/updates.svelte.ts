import type { CatalogueApplication, CatalogueUpdateCalls } from './api';

/**
 * Tasks H317 and H320: the applications that the hub installed from the catalogue on each machine, read with the
 * containers. Nothing here changes an application: Ignore and Undo change only a record of the hub (HOST-056).
 */
export class CatalogueUpdates {
  #byMachine = $state.raw<Readonly<Record<string, readonly CatalogueApplication[]>>>({});

  constructor(private readonly calls?: CatalogueUpdateCalls) {}

  /** Whether the hub of this client takes Ignore of an entry version. */
  get canIgnore(): boolean {
    return this.calls !== undefined;
  }

  /** A machine whose read fails has no line: the list says nothing that it did not read. */
  async read(machineId: string): Promise<void> {
    if (this.calls === undefined) return;
    const result = await this.calls.read(machineId);
    this.#byMachine = { ...this.#byMachine, [machineId]: result.ok ? result.value : [] };
  }

  /** The record of the managed application `applicationId` on the machine, or null. */
  of(machineId: string, applicationId: string | null): CatalogueApplication | null {
    if (applicationId === null) return null;
    return this.#byMachine[machineId]?.find((application) => application.applicationId === applicationId) ?? null;
  }

  /** HOST-056: ignore the offered version until another comes out; the problem, or '' when the hub took it. */
  async ignore(machineId: string, application: CatalogueApplication): Promise<string> {
    const update = application.update;
    if (this.calls === undefined || update === null) return '';
    const result = await this.calls.ignore(machineId, application.entryId, update.version);
    if (!result.ok) return result.error.message;
    this.#mark(machineId, application.applicationId, 'SKIPPED');
    return '';
  }

  /** HOST-056: offer the ignored version again. */
  async undo(machineId: string, application: CatalogueApplication): Promise<string> {
    if (this.calls === undefined) return '';
    const result = await this.calls.undo(machineId, application.entryId);
    if (!result.ok) return result.error.message;
    this.#mark(machineId, application.applicationId, 'UPDATE');
    return '';
  }

  #mark(machineId: string, applicationId: string, state: CatalogueApplication['state']): void {
    const shown = this.#byMachine[machineId] ?? [];
    const marked = shown.map((application) => (application.applicationId === applicationId ? { ...application, state } : application));
    this.#byMachine = { ...this.#byMachine, [machineId]: marked };
  }
}
