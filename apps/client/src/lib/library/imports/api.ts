import { graphql } from '$lib/hub/generated';
export const connections = graphql(`
  query LibraryConnections {
    libraryConnections {
      id
      label
      provider
      state
      checked
      nextRun
    }
  }
`);
export const incoming = graphql(`
  query LibraryIncoming($account: String!) {
    libraryIncoming(account: $account) {
      externalId
      title
      author
      isbn
      status
      rating
      finished
      released
    }
  }
`);
export const films = graphql(`
  query LibraryFilms {
    libraryFilms {
      id
      title
      released
      format
      placeId
      revision
      watched
    }
  }
`);
export const regions = graphql(`
  query LibraryRegions($copyId: String!) {
    libraryRegions(copyId: $copyId) {
      batchId
      copyId
      placeId
      bounds
      ordinal
      captured
    }
  }
`);
export const search = graphql(`
  query LibrarySearch($model: String!, $query: String!) {
    librarySearch(model: $model, query: $query) {
      copyId
      locator
      excerpt
      score
    }
  }
`);
export const film = graphql(`
  mutation LibraryFilm($input: LibraryFilmInput!) {
    saveLibraryFilm(input: $input)
  }
`);
export const connection = graphql(`
  mutation LibraryConnection($input: LibraryConnectionInput!) {
    manageLibraryConnection(input: $input) {
      id
      code
    }
  }
`);

export const remind = graphql(`
  mutation LibraryRemind($input: ReminderRuleInput!) {
    createReminderRule(input: $input) {
      id
    }
  }
`);
export const correct = graphql(`
  mutation LibraryCorrect($input: LibraryRegionInput!) {
    correctLibraryRegion(input: $input)
  }
`);
