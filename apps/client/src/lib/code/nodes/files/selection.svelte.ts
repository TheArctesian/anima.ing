import { admit } from '../../composer/attachments/attach';

/** Browser File handles live only for this signed-in draft. */
export class DraftFiles {
  files = $state.raw<readonly File[]>([]);
  warning = $state('');

  add(incoming: FileList | null): void {
    if (!incoming?.length) return;
    const { taken, refused } = admit([], [...this.files, ...Array.from(incoming)]);
    this.files = taken.map((item) => item.file);
    this.warning = refused.map((item) => item.words).join(' ');
  }
  paste(event: ClipboardEvent): void {
    if (!event.clipboardData?.files.length) return;
    event.preventDefault();
    this.add(event.clipboardData.files);
  }
  remove(index: number): void {
    this.files = this.files.filter((_, i) => i !== index);
    this.warning = '';
  }
  clear(): void { this.files = []; this.warning = ''; }
}

export class NodeDraft {
  text = $state('');
  readonly files = new DraftFiles();
}
