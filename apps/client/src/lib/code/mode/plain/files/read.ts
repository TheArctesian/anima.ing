import { getDocument } from 'unpdf/pdfjs';

export type ReadResult = { problem: string } | { image: string } | { text: string };
const TOO_LONG = { problem: 'Extracted text exceeds 120,000 characters.' };

async function pdf(data: Uint8Array<ArrayBuffer>): Promise<ReadResult> {
  const task = getDocument({
    data, useWorkerFetch: false, useWasm: false, disableFontFace: true, useSystemFonts: false,
    disableAutoFetch: true, disableStream: true, stopAtErrors: true, verbosity: 0, maxImageSize: 0,
  });
  try {
    const doc = await task.promise;
    if (doc.numPages > 200) return { problem: 'PDFs can contain up to 200 pages.' };
    let text = '';
    for (let pageNo = 1; pageNo <= doc.numPages; pageNo++) {
      const page = await doc.getPage(pageNo);
      const content = await page.getTextContent();
      for (const item of content.items) {
        if (!('str' in item)) continue;
        text += item.str + (item.hasEOL ? '\n' : ' ');
        if (text.length > 120_000) return TOO_LONG;
      }
      text += '\n';
      page.cleanup();
    }
    return text.trim() ? { text: text.trim() } : { problem: 'This PDF contains no selectable text.' };
  } catch (error) {
    if (error instanceof Error && error.name === 'PasswordException') return { problem: 'Unlock this PDF first.' };
    return { problem: 'Could not extract text from this PDF.' };
  } finally {
    await task.destroy();
  }
}

function picture(data: Uint8Array, mime: string): ReadResult {
  const start = String.fromCharCode(...data.subarray(0, 12));
  const matches = (mime === 'image/png' && start.startsWith('\x89PNG\r\n\x1a\n'))
    || (mime === 'image/jpeg' && start.startsWith('\xff\xd8\xff'))
    || (mime === 'image/webp' && start.startsWith('RIFF') && start.endsWith('WEBP'))
    || (mime === 'image/gif' && /^GIF8[79]a/.test(start));
  if (!matches) return { problem: 'Invalid image. Choose a PNG, JPEG, WebP or GIF.' };
  const chunks: string[] = [];
  const block = 3 * 8192;
  for (let i = 0; i < data.length; i += block) chunks.push(btoa(String.fromCharCode(...data.subarray(i, i + block))));
  return { image: 'data:' + mime + ';base64,' + chunks.join('') };
}

export async function read(file: File): Promise<ReadResult> {
  if (file.size > 10 * 1024 * 1024) return { problem: 'Each file can be up to 10 MB.' };
  if (!file.size) return { problem: 'The file is empty.' };
  const data = new Uint8Array(await file.arrayBuffer());
  if (file.type === 'application/pdf' || /\.pdf$/i.test(file.name)) return pdf(data);
  const mime = imageMime(file);
  if (mime) return picture(data, mime);
  if (data.length > 480_000) return TOO_LONG;
  try {
    const text = new TextDecoder('utf-8', { fatal: true }).decode(data);
    if (text.length > 120_000) return TOO_LONG;
    if (text.trim() && !text.includes('\0') && !text.startsWith('%PDF-')) return { text };
  } catch {
    return { problem: 'Choose a UTF-8 text or code file, PDF or image.' };
  }
  return { problem: 'The file contains no readable plain text.' };
}

function imageMime(file: File): string | undefined {
  const ext = file.name.split('.').pop()?.toLowerCase();
  const mime = file.type || ('image/' + (ext === 'jpg' ? 'jpeg' : ext ?? ''));
  if (file.type.startsWith('image/') || /\.(png|jpe?g|webp|gif)$/i.test(file.name)) return mime;
  return undefined;
}
