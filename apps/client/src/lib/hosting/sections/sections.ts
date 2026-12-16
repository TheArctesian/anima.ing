import type { IconName } from '$lib/icons/icons';

/** The address of a section of Hosting: each section has its own, so a link and the back button open it (HSE-001). */
export type HostingPath = '/hosting' | '/hosting/catalogue' | '/hosting/models' | '/hosting/library' | '/hosting/hugging-face' | '/hosting/storage' | '/hosting/routes' | '/hosting/machines' | '/hosting/projects' | '/hosting/builds';

export interface HostingSection {
  readonly path: HostingPath;
  readonly title: string;
  readonly icon: IconName;
  readonly description: string;
  /** A child of the Models section. */
  readonly below?: true;
  readonly projects?: true;
  /** A section that supplies its own body without the description. */
  readonly bare?: true;
}

/** The sections of Hosting, in the approved H129 order. */
export const HOSTING_SECTIONS: readonly HostingSection[] = [
  { path: '/hosting/machines', title: 'Machines', icon: 'carbon:bare-metal-server', description: 'The places where things can run.' },
  { path: '/hosting', title: 'Applications', icon: 'carbon:grid', description: 'Applications and containers across your machines.' },
  { path: '/hosting/catalogue', title: 'Catalogue', icon: 'carbon:catalog', description: 'The applications that ship with Anima.' },
  { path: '/hosting/models', title: 'Models', icon: 'carbon:chip', description: 'The models that run on your machines.' },
  { path: '/hosting/library', title: 'Library', icon: 'carbon:folder', description: 'The models of the library and where each one fits.', below: true },
  { path: '/hosting/hugging-face', title: 'Hugging Face', icon: 'simple-icons:huggingface', description: 'Find a model on Hugging Face and add it to the library.', below: true },
  { path: '/hosting/storage', title: 'Storage', icon: 'carbon:data-base', description: 'Docker volumes and disk usage by machine.' },
  { path: '/hosting/routes', title: 'Routes', icon: 'carbon:branch', description: 'Names of yours that the hub sends to your applications.', bare: true },
  { path: '/hosting/projects', title: 'Projects', projects: true, icon: 'carbon:folder-shared', description: 'Repositories and services by project.' },
  { path: '/hosting/builds', title: 'Builds', projects: true, icon: 'carbon:code', description: 'Recent build jobs for one project.' },
];

export function sectionOf(pathname: string): HostingSection {
  const path = pathname.replace(/\/+$/, '') || '/';
  if (path.startsWith('/hosting/route-removals/')) return section('/hosting/routes');
  return HOSTING_SECTIONS.find((section) => section.path !== '/hosting' && (path === section.path || path.startsWith(`${section.path}/`))) ?? section('/hosting');
}

export function section(path: HostingPath): HostingSection {
  return HOSTING_SECTIONS.find((each) => each.path === path) as HostingSection;
}
