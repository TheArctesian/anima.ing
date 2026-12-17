/** Decode EAN-13 locally. Only the reviewed ISBN leaves the device for metadata lookup. */
export async function readBarcode(file: File) {
  const bitmap = await createImageBitmap(file);
  try {
    const scale = Math.min(1, 1920 / Math.max(bitmap.width, bitmap.height));
    const canvas = document.createElement('canvas');
    canvas.width = bitmap.width * scale;
    canvas.height = bitmap.height * scale;
    const ctx = canvas.getContext('2d');
    if (!ctx) throw new Error('Photo unavailable');
    ctx.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    const { data, width, height } = ctx.getImageData(0, 0, canvas.width, canvas.height);
    const gray = new Uint8ClampedArray(width * height);
    for (let i = 0; i < gray.length; i++) gray[i] = (data[i * 4] + 2 * data[i * 4 + 1] + data[i * 4 + 2]) / 4;
    return await decode(gray, width, height);
  } finally {
    bitmap.close();
  }
}
export async function decode(gray: Uint8ClampedArray, width: number, height: number) {
  const { BinaryBitmap, HybridBinarizer, RGBLuminanceSource, EAN13Reader, DecodeHintType } = await import('@zxing/library');
  const source = new RGBLuminanceSource(gray, width, height);
  const image = new BinaryBitmap(new HybridBinarizer(source));
  const code = new EAN13Reader().decode(image, new Map([[DecodeHintType.TRY_HARDER, true]])).getText();
  if (!/^97[89]\d{10}$/.test(code)) throw new Error('Expected an ISBN');
  return code;
}
