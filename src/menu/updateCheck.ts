/** K66: asks GitHub for the latest release at most once a day, from the pet's window (K96), and (K73) when the user asks in the menu. */
const LATEST_RELEASE_API = 'https://api.github.com/repos/Tj3n/CatTyping/releases/latest';
const UPDATE_CHECK_STORAGE_KEY = 'kurocat_update_check';
const DAY_MS = 24 * 60 * 60 * 1000;

function parseVersion(version: string): number[] | null {
  const m = /^v?(\d+)\.(\d+)\.(\d+)$/.exec(version);
  return m ? m.slice(1).map(Number) : null;
}

export function isNewerVersion(candidate: string, current: string): boolean {
  const a = parseVersion(candidate);
  const b = parseVersion(current);
  if (!a || !b) return false;
  const i = a.findIndex((n, k) => n !== b[k]);
  return i >= 0 && a[i] > b[i];
}

function readStored(): { at: number; version: string } {
  try {
    const { at, version } = JSON.parse(localStorage.getItem(UPDATE_CHECK_STORAGE_KEY) ?? '');
    if (typeof at === 'number' && typeof version === 'string') return { at, version };
  } catch {
    // Nothing stored yet, or unreadable: check again.
  }
  return { at: 0, version: '' };
}

/** Asks GitHub now and stores the answer: the latest release's version without its "v", '' when it has none. */
export async function askLatestRelease(now = Date.now()): Promise<string> {
  const res = await fetch(LATEST_RELEASE_API);
  if (!res.ok) throw new Error(`GitHub answered ${res.status}`);
  const tag = String((await res.json()).tag_name);
  const version = parseVersion(tag) ? tag.replace(/^v/, '') : '';
  localStorage.setItem(UPDATE_CHECK_STORAGE_KEY, JSON.stringify({ at: now, version }));
  return version;
}

/** K96: the last answer, for the menu; '' when there is none yet. */
export function storedRelease(): string {
  return readStored().version;
}

/** The same from the day's stored answer, '' when unknown. A failed check is tried again at the next call. */
export async function latestRelease(now = Date.now()): Promise<string> {
  const stored = readStored();
  if (now >= stored.at && now - stored.at < DAY_MS) return stored.version;
  try {
    return await askLatestRelease(now);
  } catch {
    return stored.version;
  }
}
