/** A file outside a drop target must not replace the application with the file. */
export function keepFileDropInApp(event: DragEvent): void {
  const transfer = event.dataTransfer;
  if (event.defaultPrevented || transfer === null || !transfer.types.includes('Files')) return;
  event.preventDefault();
  if (event.type === 'dragover') transfer.dropEffect = 'none';
}
