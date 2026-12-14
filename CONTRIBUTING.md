# Contributing to Anima

Thank you for your help. Before you open your first pull request:

1. Read the [Anima Contributor Licence Agreement](CLA.md). You keep the copyright in your work.
   The agreement lets us release your contribution under the project's open-source licence and
   under other licences, including the commercial licences that fund the project.
2. Agree to it: post this comment on your pull request.

   > I have read the Anima Contributor Licence Agreement, version 1.0, and I agree to it.

   We cannot merge a pull request until each of its authors has agreed. You agree one time; your
   agreement covers your later contributions.
3. If your change includes code, text or images that a different person made, say so in the pull
   request. Give the source and its licence, and keep its licence notice.

Then follow the rules in [AGENTS.md](AGENTS.md): they say how to find the plan that owns your
change, which branch to start from, and which gates must pass.

The name and the logo of Anima are trademarks. If you share a fork, read the
[trademark policy](TRADEMARKS.md) first.

## Device leasing ports

Record each copied or ported file in [Third-party notices](THIRD_PARTY_NOTICES.md). Read the pinned upstream license and any source or vendor NOTICE at the time of the port. Keep the copyright and permission text for MIT sources. Keep applicable Apache 2.0 notices, mark the changed files and credit the upstream source in the commit message.

## Development and release branches

Start a short-lived branch from `dev` and use `dev` as the target for your pull request.
Run `bun run gates:fast` before pushing. GitHub runs the branch checks, then the merge train
checks the combined result before landing it on `dev`.

After cutover, `staging` qualifies a pinned `dev` tree for the opt-in desktop nightly,
internal TestFlight, and Anima OS preview. `main` publishes the stable release from a qualified staging tree,
with scheduled promotion on Sunday and Wednesday at 03:00 Pacific time once enabled. For the operating rules,
see [AGENTS.md](AGENTS.md#development-and-release-branches) and the
[release cutover procedure](docs/procedures/releases.md#staged-release-cutover-b8l).
