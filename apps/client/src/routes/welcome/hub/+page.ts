import { redirect } from '@sveltejs/kit';

/* The "Join a hub" chooser is now the first screen itself; an old link to it opens Welcome (FRN-001). */
export function load(): never {
  redirect(308, '/welcome');
}
