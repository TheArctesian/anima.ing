/** The name of the build that the hub serves now, or `null` when the file cannot be read (offline, or a hub that does not serve it). */
export async function fetchServedBuild(fetcher: typeof fetch = fetch): Promise<string | null> {
  try {
    const response = await fetcher('/_app/version.json', { cache: 'no-store' });
    if (!response.ok) return null;
    const body: unknown = await response.json();
    if (typeof body === 'object' && body !== null && 'version' in body && typeof body.version === 'string') return body.version;
    return null;
  } catch {
    // A check that cannot read the file says nothing: the next trigger asks again (UPD-016).
    return null;
  }
}
