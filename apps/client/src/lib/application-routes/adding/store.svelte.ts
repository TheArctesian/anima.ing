import type { AddCalls, Added } from './api';
import { EMPTY_DRAFT, kindOff, missing, routeInput, withKind, type Draft } from './draft';
import type { RouteTarget } from './targets';
import type { ApplicationRouteInput, ApplicationRouteKind } from '$lib/hub/generated/graphql';

export interface RouteReview {
  readonly input: ApplicationRouteInput;
  readonly target: RouteTarget;
}

export type TargetsStatus = 'loading' | 'ready' | 'failed';

/** Add a route (task H21, H40): the applications to choose from, the draft, and the one call to the hub. */
export class RouteAdding {
  status = $state<TargetsStatus>('loading');
  problem = $state('');
  targets = $state.raw<readonly RouteTarget[]>([]);
  unread = $state.raw<readonly string[]>([]);
  draft: Draft;
  /** The person pressed Add route: the form now says what is missing. */
  tried = $state(false);
  sending = $state(false);
  review = $state.raw<RouteReview | null>(null);
  /** The refusal of the hub, in its words; empty when it did not refuse. */
  refusal = $state('');

  /** `hosted`: no streams (OD-HOST-47). `onAdded` gets the new route once the hub has kept it. */
  constructor(
    private readonly calls: AddCalls,
    readonly hosted: boolean,
    private readonly onAdded: (added: Added) => void,
    kind: ApplicationRouteKind = 'WEB',
  ) {
    this.draft = $state.raw(kindOff(kind, hosted) === null ? withKind(EMPTY_DRAFT, kind) : EMPTY_DRAFT);
  }

  get lacks(): string | null {
    return missing(this.draft, this.targets);
  }

  get target(): RouteTarget | undefined {
    return this.targets.find((each) => each.key === this.draft.target);
  }

  async load(): Promise<void> {
    this.status = 'loading';
    const result = await this.calls.targets();
    if (!result.ok) {
      this.problem = result.error.message;
      this.status = 'failed';
      return;
    }
    this.targets = result.value.targets;
    this.unread = result.value.unread;
    this.status = 'ready';
  }

  change(part: Partial<Omit<Draft, 'kind'>>): void {
    this.draft = { ...this.draft, ...part };
  }

  chooseKind(kind: ApplicationRouteKind): void {
    if (kindOff(kind, this.hosted) === null) this.draft = withKind(this.draft, kind);
  }

  choose(target: RouteTarget, port: number | null): void {
    this.draft = { ...this.draft, target: target.key, port };
  }

  edit(): void {
    this.review = null;
    this.refusal = '';
  }

  async submit(): Promise<void> {
    this.tried = true;
    if (this.sending) return;
    let input = this.review?.input;
    if (input === undefined) {
      const target = this.target;
      if (this.lacks !== null || target === undefined) return;
      input = routeInput(this.draft, target);
      if (input.kind !== 'WEB') {
        this.refusal = '';
        this.review = { input, target };
        return;
      }
    }

    this.sending = true;
    this.refusal = '';
    const result = await this.calls.add(input);
    this.sending = false;
    if (result.ok) this.onAdded(result.value);
    else this.refusal = result.error.message;
  }
}
