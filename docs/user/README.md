# The user pages

This folder holds the source of the user documentation of Anima.ing, which the docs site `https://docs.anima.ing` will publish.

Each page is one Markdown file in this folder. A change to a function and the change to its page can be in one commit. The requirements of the pages and the site are in [user-documentation.md](../proposals/user-documentation.md) Section 6. This file and [STYLE.md](STYLE.md) are rules for the people and agents that write the pages. They are not pages, so they can name requirements (UDOC) and rulings. A page cannot (UDOC-019).

The docs site is not built yet. Its code will be in `apps/docs/` (UDOC-003). Until it exists, nothing in this folder is published.

## Folders

Each folder is one group of the side menu. The table gives the order of the side menu (UDOC-009). The list of the pages of each group is in Section 6.2.1 of the proposal. This file does not copy it.

| Folder | Group in the side menu | The pages tell you how to |
| --- | --- | --- |
| [get-started/](get-started/README.md) | Get started | Install Anima.ing, do the first run, and add your first device and your phone |
| [reach/](reach/README.md) | Reach your machines | Open SSH, a desktop or a web interface of a device, and use the VPN |
| [watch/](watch/README.md) | Watch your machines | Watch your devices with checks, metrics and notifications |
| [agents/](agents/README.md) | Use AI agents | Use the `anima` command and `anima mcp` with a coding agent |
| [self-host/](self-host/README.md) | Run your own hub | Run, back up, move and update a hub of your own |
| [reference/](reference/README.md) | Reference | Look up each command, each MCP tool, each setting, and each outbound connection |
| [help/](help/README.md) | Help | Find a fix, remove Anima.ing, and read the release notes |

A concept page is in the group of the first task that needs it.

## Files

- One Markdown file is one page. The path of the file gives the address of the page: `reach/ssh.md` is `https://docs.anima.ing/reach/ssh`. Write the file name in lower case, with a hyphen between words.
- A page starts with its title (`# Title`). The next line is one plain sentence that says what the page is for (UDOC-011).
- A file named `README.md` is not a page. Each folder has one, so that the folder exists before its pages.
- `STYLE.md` is the style guide. Each page follows it (UDOC-017).

## Generated files

Some pages are generated from the code (UDOC-021, UDOC-022). Do not edit them by hand. Change the code, then generate the page again.

| Page | Made from | Command that writes it again |
| --- | --- | --- |
| [reference/cli.md](reference/cli.md) | The `///` comment of each visible command, argument and flag of `crates/anima-cli` (UDOC-021, UDOC-024) | `ANIMA_WRITE_REFERENCE=1 cargo test -p anima-cli --test it reference::` |

A test fails when a generated page differs from what the code gives (UDOC-023), and when a visible command has no help text (UDOC-025). The tests are in `crates/anima-cli/tests/it/reference.rs`. Each generated page is in [quality/generated.txt](../../quality/generated.txt), so the code-quality gates do not measure it, and the documents gate does not read its links.

## Rules

- **Only what a user can get.** A page describes only what is released on `main`. A function that is released but not public carries the tag "Not public yet" and one sentence that says how to get it (UDOC-016).
- **One owner for each fact.** A page explains. It does not define a requirement. If a page and the code do not agree, the page is wrong.
- **The repository is public.** A page holds no secret, no price, no cost, no funding fact and no trademark finding (UDOC-020). For a price, a page links to the pricing page of `www.anima.ing`. That page does not exist yet, so no page shows a price.
- **Outbound connections.** A change that adds or changes an outbound network connection also changes the page "Privacy and outbound connections" (UDOC-043). The inventory of each connection, with its code path, is in [ud0-inventory.md](../research/user-documentation/ud0-inventory.md).
- **Links.** Link to a different page with a relative link to its file, for example `../reach/ssh.md` from a page in `get-started/`. `bun run quality:documents` checks each relative link in this folder. It also reads a link in a code span, so do not write a link to a page that does not exist yet as an example.
