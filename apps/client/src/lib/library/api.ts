import { graphql } from '$lib/hub/generated';
import type { Hub } from '$lib/hub/hub';

export const listBooks = graphql(`
  query LibraryList($after: String) {
    libraryBooks(after: $after) {
      id
      revision
      workId
      translationId
      editionId
      title
      author
      written
      writtenUntil
      approximate
      firstPublished
      origin
      synopsis
      translator
      language
      translationYear
      editionYear
      isbn
      format
      placeId
      spot
      ownership
      personId
      lentOn
      status
      finished
      rating
      page
      pages
      notes
    }
  }
`);
export const lookupBooks = graphql(`
  query LibraryLookup($isbn: String!) {
    libraryLookup(isbn: $isbn) {
      isbn
      title
      author
      editionYear
      pages
      coverJpeg
    }
  }
`);
export const saveBooks = graphql(`
  mutation LibrarySave($input: LibraryBookInput!, $proposalId: String, $tracker: LibraryImportInput) {
    saveLibraryBook(input: $input, proposalId: $proposalId, tracker: $tracker) {
      id
      revision
      workId
      translationId
      editionId
      title
      author
      written
      writtenUntil
      approximate
      firstPublished
      origin
      synopsis
      translator
      language
      translationYear
      editionYear
      isbn
      format
      placeId
      spot
      ownership
      personId
      lentOn
      status
      finished
      rating
      page
      pages
      notes
    }
  }
`);
export const scanBooks = graphql(`
  mutation LibraryScan($model: String!, $kind: String!, $image: String!) {
    scanLibrary(model: $model, kind: $kind, image: $image) {
      batchId
      proposalId
      bounds
      fields {
        name
        value
        confidence
      }
    }
  }
`);
export const notesBooks = graphql(`
  query LibraryNotes($copyId: String!) {
    libraryNotes(copyId: $copyId) {
      id
      copyId
      locator
      passage
      handwriting
    }
  }
`);
export const annotateBooks = graphql(`
  mutation LibraryAnnotate($input: LibraryNoteInput!) {
    addLibraryNote(input: $input) {
      id
      copyId
      locator
      passage
      handwriting
    }
  }
`);

export const discard = graphql(`
  mutation LibraryDiscard($id: ID!) {
    rejectExtraction(id: $id) {
      id
    }
  }
`);
export const places = graphql(`
  query LibraryPlaces {
    places {
      id
      title
    }
  }
`);
export async function loadBooks(hub: Hub) {
  const result: import('$lib/hub/generated/graphql').LibraryListQuery['libraryBooks'] = [];
  let after: string | null = null;
  for (;;) {
    const response: import('$lib/hub/hub').HubResult<import('$lib/hub/generated/graphql').LibraryListQuery> = await hub.request(
      listBooks,
      { after },
    );
    if (!response.ok) throw new Error(response.error.message);
    const page: typeof result = response.value.libraryBooks;
    result.push(...page);
    if (page.length < 200) return result;
    after = page.at(-1)?.id ?? null;
  }
}
export const createShelf = graphql(`
  mutation LibraryShelf($input: PlaceInput!) {
    createPlace(input: $input) {
      id
      title
    }
  }
`);
export const resume = graphql(`
  query LibraryResume {
    extractionProposals(state: PROPOSED) {
      id
      owner
      form
      fields {
        name
        value
        confidence
      }
    }
  }
`);
export const links = graphql(`
  query LibraryImportLinks($provider: String!, $account: String!) {
    libraryImportLinks(provider: $provider, account: $account) {
      externalId
      copyId
    }
  }
`);
export const coverFiles = graphql(`
  query LibraryCoverFiles($owner: String!) {
    attachments(owner: $owner) {
      id
      name
      mediaType
      key
      size
    }
  }
`);
