import type { HubResult } from '$lib/hub/hub';
import type { CatalogueCalls } from '../api';
import type { Plan } from './api';

/** Retain the observation only for this open recipe and target across inspector layout changes. */
export class RecipeReview {
  private selected = $state('');
  read = $state.raw<{ readonly id: string; readonly result: HubResult<Plan> | null } | null>(null);

  constructor(private readonly recipe: string, readonly fixed: string | undefined) {}

  get choice(): string { return this.selected; }

  set choice(value: string) {
    if (this.selected !== value) this.read = null;
    this.selected = value;
  }

  async refresh(target: string, load: CatalogueCalls['plan']): Promise<void> {
    if (!target || target !== (this.fixed ?? this.selected)) return;
    if (this.read?.id === target && this.read.result === null) return;
    const pending = { id: target, result: null };
    this.read = pending;
    const result = await load(this.recipe, target);
    if (pending === this.read) this.read = { id: target, result };
  }
}
