// A PDF as a word processor writes it: compressed pages of text in a standard font (pure).
import { deflateSync } from "node:zlib";

const LINES = 9;
const LINE = "The store reads the rows of one device in one statement and";

const pageText = (page: number): string =>
  ["BT /F1 11 Tf 14 TL 60 760 Td", ...Array.from({ length: LINES }, (_, at) => `(${page}.${at + 1} ${LINE}) Tj T*`), "ET"].join("\n");

/** The number of an object: the catalogue, the list of pages and the font are 1 to 3; each page has two. */
const pageAt = (page: number): number => 4 + page * 2;

/** A PDF of `pages` pages with about 580 characters each, so that 200 stay under the 120,000 that the page reads. */
export function pdfOf(pages: number): Buffer {
  const objects: Buffer[] = [
    Buffer.from("<< /Type /Catalog /Pages 2 0 R >>"),
    Buffer.from(`<< /Type /Pages /Count ${pages} /Kids [${Array.from({ length: pages }, (_, at) => `${pageAt(at)} 0 R`).join(" ")}] >>`),
    Buffer.from("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"),
  ];
  for (let page = 0; page < pages; page++) {
    const text = deflateSync(Buffer.from(pageText(page + 1)));
    objects.push(Buffer.from(`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R >> >> /Contents ${pageAt(page) + 1} 0 R >>`));
    objects.push(Buffer.concat([Buffer.from(`<< /Length ${text.length} /Filter /FlateDecode >>\nstream\n`), text, Buffer.from("\nendstream")]));
  }
  const parts: Buffer[] = [Buffer.from("%PDF-1.4\n")];
  let length = 9;
  let table = `xref\n0 ${objects.length + 1}\n0000000000 65535 f \n`;
  for (const [at, object] of objects.entries()) {
    const whole = Buffer.concat([Buffer.from(`${at + 1} 0 obj\n`), object, Buffer.from("\nendobj\n")]);
    table += `${String(length).padStart(10, "0")} 00000 n \n`;
    parts.push(whole);
    length += whole.length;
  }
  parts.push(Buffer.from(`${table}trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${length}\n%%EOF\n`));
  return Buffer.concat(parts);
}
