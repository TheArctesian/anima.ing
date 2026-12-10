/** One way to reach a hub (FRN-001). */
export interface Choice {
  readonly id: 'sign-in' | 'join' | 'address' | 'create';
  readonly title: string;
  readonly line: string;
  readonly href: '/welcome/hosted' | '/welcome/join' | '/welcome/address' | '/sign-in' | '/welcome/create';
  readonly off: string | null;
}

export interface ChoicePlace {
  readonly deviceLink: boolean;
  readonly cloudAccount: boolean;
  readonly localHub: boolean;
  readonly carried: boolean;
}

/** The first screen's one choice; it needs a shell that joins over the link and has the cloud commands (HMD-022, R-129). */
export function signInChoice(place: ChoicePlace): Choice {
  return {
    id: 'sign-in',
    title: 'Sign in',
    line: 'With your Anima.ing account.',
    href: '/welcome/hosted',
    off: place.deviceLink && place.cloudAccount ? null : 'Needs the Anima.ing app.',
  };
}

/** The ways to reach a hub of one's own, in order (FRN-001, HMD-022). */
export function hubChoices(place: ChoicePlace): readonly Choice[] {
  return [
    {
      id: 'join',
      title: 'Join with an invite',
      line: 'Link this device to a hub with an invite.',
      href: '/welcome/join',
      // The desktop shell runs anima-link; a phone runs the link inside the app (MOB-031, M3-1).
      off: place.deviceLink ? null : 'Needs the Anima.ing app.',
    },
    {
      id: 'address',
      title: place.deviceLink ? 'Use a hub address' : 'Sign in to this hub',
      line: place.deviceLink ? 'Enter the address of a hub your team runs.' : 'For a different hub, open its address in your browser.',
      href: place.deviceLink ? '/welcome/address' : '/sign-in',
      off: null,
    },
    {
      id: 'create',
      title: 'Create a hub on this computer',
      line: 'This computer runs the hub. Other devices join it.',
      href: '/welcome/create',
      off: !place.localHub ? 'Desktop app only.' : place.carried ? null : 'This build does not carry the hub programs.',
    },
  ];
}

/** One way on the first screen: a button that opens its page. */
export interface Way {
  readonly id: Choice['id'];
  readonly title: string;
  readonly href: Choice['href'];
}

export interface FirstRunChoices {
  /** The ways this device can use, in order; the first is the filled button. */
  readonly ways: readonly Way[];
  /** Making a hub on this computer, when this build can. */
  readonly create: Way | null;
  /** Why ways are missing, when some need the app. */
  readonly note: string | null;
  readonly signUp: Choice['href'] | null;
}

const WAY_TITLES: Record<Choice['id'], string> = {
  'sign-in': 'Continue with Anima.ing account',
  join: 'Continue with an invite',
  address: 'Continue with a hub address',
  create: 'Create a hub on this computer',
};

/** The first screen in one list (FRN-001, HMD-022): the account, an invite, a hub address, then making a hub here. */
export function firstRunChoices(place: ChoicePlace): FirstRunChoices {
  const account = signInChoice(place);
  const [join, address, create] = hubChoices(place);
  const usable = [account, join, address].filter((choice): choice is Choice => choice !== undefined && choice.off === null);
  const ways = usable.map((choice) => ({
    id: choice.id,
    // In a browser the address way signs in to the hub that served the page (CLI-001).
    title: choice.href === '/sign-in' ? choice.title : WAY_TITLES[choice.id],
    href: choice.href,
  }));
  const missing = [account, join].some((choice) => choice !== undefined && choice.off !== null);
  return {
    ways,
    create: create !== undefined && create.off === null ? { id: 'create', title: WAY_TITLES.create, href: create.href } : null,
    note: missing ? 'The Anima.ing account and invites need the Anima.ing app.' : null,
    signUp: account.off === null ? account.href : null,
  };
}
