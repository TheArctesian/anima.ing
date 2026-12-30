import { usePage } from '$lib/page/workspace/context';
import { SECTIONS } from './index';

export function sectionSelection() {
  const panelPage = usePage();
  let selected = $state(location.hash.slice(1) || SECTIONS.account.id);
  function select(id: string): void {
    selected = id;
    history.pushState(history.state, '', `#${id}`);
  }
  $effect(() => {
    if (!panelPage.active) return;
    if (panelPage.url.hash) selected = panelPage.url.hash.slice(1);
    const path = location.pathname;
    const changed = () => {
      if (location.pathname === path) selected = location.hash.slice(1) || SECTIONS.account.id;
    };
    window.addEventListener('hashchange', changed);
    window.addEventListener('popstate', changed);
    return () => {
      window.removeEventListener('hashchange', changed);
      window.removeEventListener('popstate', changed);
    };
  });
  return { get selected() { return selected; }, select };
}
