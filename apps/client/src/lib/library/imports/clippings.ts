export function clippings(text: string) {
  return text
    .replaceAll('\r', '')
    .split(/^={10,}\s*$/m)
    .flatMap((part) => {
      const [source, metadata, ...rest] = part.trim().split('\n');
      const text = rest.join('\n').trim();
      const info = metadata?.match(/^-\s+(?:Your )?(Highlight|Note) (?:on )?([^|]+)/i);
      if (!info || !source || !text) return [];
      return [{ source, text, location: info[2].trim(), note: info[1].toLowerCase() === 'note' }];
    });
}
