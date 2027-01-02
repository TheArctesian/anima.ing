/** The providers of cloud models in Settings > Integrations (ITG-017). Pure. */
import type { ModelUpstreamKind, ModelProvidersQuery } from '$lib/hub/generated/graphql';

export type ModelProvider = ModelProvidersQuery['modelUpstreams'][number];

export interface KnownProvider {
  readonly key: string;
  readonly name: string;
  readonly kind: ModelUpstreamKind;
  /** The place that never changes, or the question for it. */
  readonly place: string | { readonly label: string; readonly placeholder: string; readonly constraint?: string };
  /** The page where a person makes a key. */
  readonly page?: string;
}

const OPENROUTER = 'https://openrouter.ai/api/v1/';
const OTHER = 'other';
const NONE = 'No models chosen yet';

export const KNOWN_PROVIDERS: readonly KnownProvider[] = [
  { key: 'openrouter', name: 'OpenRouter', kind: 'OPENAI_COMPATIBLE', place: OPENROUTER, page: 'https://openrouter.ai/settings/keys' },
  { key: 'anthropic', name: 'Anthropic', kind: 'ANTHROPIC', place: '' },
  { key: 'bedrock', name: 'Amazon Bedrock', kind: 'BEDROCK', place: { label: 'AWS region', placeholder: 'us-east-1' } },
  { key: 'foundry', name: 'Microsoft Foundry', kind: 'FOUNDRY', place: { label: 'Resource name', placeholder: 'my-team' } },
  { key: OTHER, name: 'Another model provider', kind: 'OPENAI_COMPATIBLE', place: { label: 'Address', placeholder: 'https://api.example.com/v1', constraint: 'It needs an API that is compatible with OpenAI.' } },
];

export const knownProvider = (key: string): KnownProvider | undefined => KNOWN_PROVIDERS.find((each) => each.key === key);

export function belongsTo(service: KnownProvider, { kind, place }: Pick<ModelProvider, 'kind' | 'place'>): boolean {
  if (kind !== service.kind) return false;
  return kind !== 'OPENAI_COMPATIBLE' || (place === OPENROUTER) === (service.place === OPENROUTER);
}

/** The longest label of the host, without the last: `deepinfra` of `https://api.deepinfra.com/v1`. */
function hostWord(address: string): string {
  const host = URL.parse(address.trim())?.hostname ?? '';
  const [word = ''] = host.split('.').slice(0, -1).toSorted((a, b) => b.length - a.length);
  return word.replace(/[^a-z0-9-]/g, '').slice(0, 28).replace(/^-+|-+$/g, '');
}

/** The first part of the name of each model in a program. The hub takes 1 to 32 small letters, digits and hyphens. */
export function nameFor(service: KnownProvider, place: string, taken: readonly string[]): string {
  const word = (service.key === OTHER ? hostWord(place) : service.key) || 'models';
  let name = word;
  for (let number = 2; taken.includes(name); number += 1) name = `${word}-${String(number)}`;
  return name;
}

export const offeredWords = (models: number): string => (models === 0 ? NONE : `${String(models)} model${models === 1 ? '' : 's'}`);

/** The place, when the person gave it. */
export const placeWords = ({ place }: ModelProvider): string => (place === '' || place === OPENROUTER ? '' : `${place} · `);

/** One line of facts for the row of a service. */
export function factsOf(mine: readonly ModelProvider[]): string {
  const models = mine.reduce((sum, each) => sum + each.models.length, 0);
  return mine.length > 1 ? `${String(mine.length)} accounts, ${offeredWords(models).toLowerCase()}` : offeredWords(models);
}
