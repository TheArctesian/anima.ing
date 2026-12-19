import { expect, it } from 'vitest';
import { read } from './read';

function documentFile(): File {
  const stream = 'BT /F1 12 Tf 20 40 Td (Offline text) Tj ET';
  const bodies = [
    '<< /Type /Catalog /Pages 2 0 R >>',
    '<< /Type /Pages /Count 1 /Kids [3 0 R] >>',
    '<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 100] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>',
    '<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>',
    '<< /Length ' + String(stream.length) + ' >>\nstream\n' + stream + '\nendstream',
  ];
  let data = '%PDF-1.4\n';
  let xref = 'xref\n0 6\n0000000000 65535 f \n';
  for (const [index, body] of bodies.entries()) {
    xref += String(data.length).padStart(10, '0') + ' 00000 n \n';
    data += String(index + 1) + ' 0 obj\n' + body + '\nendobj\n';
  }
  data += xref + 'trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n' + String(data.length) + '\n%%EOF\n';
  return new File([data], 'report.pdf');
}

it('extracts PDF text and code offline and refuses malformed or oversized documents', async () => {
  expect(await read(documentFile())).toEqual({ text: 'Offline text' });
  expect(await read(new File(['fn main() {}'], 'app.rs'))).toEqual({ text: 'fn main() {}' });
  expect(await read(new File(['invalid'], 'failed.pdf'))).toHaveProperty('problem');
  expect(await read(new File(['\0'], 'binary.txt'))).toHaveProperty('problem');
  expect(await read(new File(['x'.repeat(120_001)], 'long.md'))).toHaveProperty('problem');
});

it('requires a matching image signature and emits only an inline data URL', async () => {
  expect(await read(new File(['https://example.org/test'], 'test.jpg'))).toHaveProperty('problem');
  expect(await read(new File([Uint8Array.of(255, 216, 255)], 'image.jpg'))).toEqual({ image: 'data:image/jpeg;base64,/9j/' });
});
