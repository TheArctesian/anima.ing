import type { Pair } from '$lib/page/pair';
import type { ProjectRepository } from '../api';

type Facts = Pick<ProjectRepository, 'primaryLanguage' | 'stars' | 'sizeKib' | 'lastCommitAt' | 'commitCount' | 'createdAt'>;

/** The day of an ISO time, as the hub gives it in UTC. */
function day(iso: string): string {
  return iso.slice(0, 10);
}

function size(kib: number): string {
  if (kib < 1024) return `${String(kib)} KiB`;
  const mib = kib / 1024;
  return mib < 1024 ? `${mib.toFixed(1)} MiB` : `${(mib / 1024).toFixed(1)} GiB`;
}

/** The facts that the hub stores from GitHub (PRO-071); a fact the hub does not know is left out. */
export function repositoryFacts(repository: Facts): Pair[] {
  const pairs: Pair[] = [];
  if (repository.primaryLanguage != null) pairs.push({ label: 'Language', value: repository.primaryLanguage, icon: 'carbon:code' });
  if (repository.lastCommitAt != null) pairs.push({ label: 'Last commit', value: day(repository.lastCommitAt), icon: 'carbon:time' });
  if (repository.commitCount != null) pairs.push({ label: 'Commits', value: repository.commitCount.toLocaleString('en'), icon: 'carbon:activity' });
  if (repository.stars != null) pairs.push({ label: 'Stars', value: String(repository.stars) });
  if (repository.sizeKib != null) pairs.push({ label: 'Size', value: size(repository.sizeKib), icon: 'carbon:data-base' });
  if (repository.createdAt != null) pairs.push({ label: 'Created', value: day(repository.createdAt) });
  return pairs;
}
