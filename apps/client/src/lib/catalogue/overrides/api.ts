import { graphql } from '$lib/hub/generated';
import type {
  ApproveCatalogueOverrideMutation,
  CatalogueOverrideApprovalInput,
  CatalogueOverridePreparationInput,
  CatalogueOverrideProposalInput,
  CatalogueOverrideRecipeQuery,
  CatalogueOverrideReviewQuery,
  PreviewCatalogueOverrideQuery,
} from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

graphql(`fragment OverrideSlotValue on CatalogueOverrideValue {
  __typename
  ... on CatalogueOverridePortValue { service publishedPort containerPort protocol bindScope }
  ... on CatalogueOverrideBooleanValue { enabled }
  ... on CatalogueOverrideIntegerValue { number }
  ... on CatalogueOverrideChoiceValue { choice }
}`);
graphql(`fragment ExactCatalogueOverridePlan on CatalogueOverridePlan {
  digest entryId entryName entryVersion recipeRevision deviceId deviceName imageDigests
  effective { slot label default { ...OverrideSlotValue } effective { ...OverrideSlotValue } }
}`);
graphql(`fragment CatalogueBrowserOverrideRequest on CatalogueOverrideRequest {
  id revision expiresAt state blocker reviewPath applicationId
  plan { ...ExactCatalogueOverridePlan }
  admission { state reason readAt expiresAt }
  jobId jobState outcome health
}`);

const DISCOVERY = graphql(`query CatalogueOverrideDiscovery($id: String!) {
  catalogueEntry(id: $id) { id overrideSlots { id } }
}`);
const RECIPE = graphql(`query CatalogueOverrideRecipe($id: String!) {
  catalogueEntry(id: $id) {
    id name version hostingRevision
    overrideSlots { id label kind minimum maximum choices { id label } default { ...OverrideSlotValue } }
  }
}`);
const PREVIEW = graphql(`query PreviewCatalogueOverride($input: CatalogueOverrideProposalInput!) {
  catalogueOverridePlan(input: $input) { ...ExactCatalogueOverridePlan }
}`);
const PREPARE = graphql(`mutation PrepareCatalogueOverride($input: CatalogueOverridePreparationInput!) {
  prepareCatalogueOverride(input: $input) { ...CatalogueBrowserOverrideRequest }
}`);
const REVIEW = graphql(`query CatalogueOverrideReview($id: ID!) {
  catalogueOverrideReview(id: $id) { ...CatalogueBrowserOverrideRequest }
}`);
const CHECK = graphql(`mutation CheckCatalogueOverride($id: ID!, $revision: Int!) {
  checkCatalogueOverrideAdmission(input: { id: $id, revision: $revision }) { ...CatalogueBrowserOverrideRequest }
}`);
const APPROVE = graphql(`mutation ApproveCatalogueOverride($input: CatalogueOverrideApprovalInput!) {
  approveCatalogueOverride(input: $input) { ...CatalogueBrowserOverrideRequest }
}`);

export type Recipe = NonNullable<CatalogueOverrideRecipeQuery['catalogueEntry']>;
export type Slot = Recipe['overrideSlots'][number];
export type SlotValue = Slot['default'];
export type Plan = PreviewCatalogueOverrideQuery['catalogueOverridePlan'];
export type Review = NonNullable<CatalogueOverrideReviewQuery['catalogueOverrideReview']>;
export type Approval = ApproveCatalogueOverrideMutation['approveCatalogueOverride'];

export function overrideApi(hub: Pick<Hub, 'request'>) {
  return {
    available: async (id: string): Promise<boolean> => {
      const found = await hub.request(DISCOVERY, { id });
      const recipe = found.ok ? found.value.catalogueEntry : null;
      return recipe?.id === id && (recipe.overrideSlots?.length ?? 0) > 0;
    },
    recipe: (id: string) => hub.request(RECIPE, { id }),
    preview: (input: CatalogueOverrideProposalInput) => hub.request(PREVIEW, { input }),
    prepare: (input: CatalogueOverridePreparationInput) => hub.request(PREPARE, { input }),
    review: (id: string) => hub.request(REVIEW, { id }),
    check: (id: string, revision: number) => hub.request(CHECK, { id, revision }),
    approve: (input: CatalogueOverrideApprovalInput) => hub.request(APPROVE, { input }),
  };
}
