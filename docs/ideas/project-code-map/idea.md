# A code map of a project

- From: the operator, 2026-12-09
- Source: a chat with a coding session, about the redesign of the Projects screen
- Status: Framed
- Serves: row 4.6 Projects of [plan/priorities.md](../../plan/priorities.md). Not confirmed.
- Owner if it becomes work: [projects-and-builds-plan.md](../../plans/projects-and-builds-plan.md) (the project page; group PL, the Projects list and page). The open-in-a-pane form can be an extension of [agent-tools-as-extensions.md](../../proposals/agent-tools-as-extensions.md).
- Effort: L for a map of our own; S for a link to Code Canvas. Recommendation: could. Do the link first; build our own map only if the operator uses the link.

## The idea

A project page can show its code as a map that you can zoom: each file is a card, each folder is a box around its files, and a line joins two files when one imports the other. The operator saw this in Code Canvas (codecanvas.app) and asked for it as an extension of the Projects redesign. The same zoomable surface can start one level higher: the groups of projects are transparent boxes, the projects are smaller boxes in them, and a zoom into a project opens its code map. Anima does not embed or copy Code Canvas. Anima can link to it, or build its own map from open parts.

## Evidence

- The public guide of Code Canvas (codecanvas.app/guide, read 2026-12-09). It says:
  - A file is a node and a folder is a node too. When you collapse a folder, its outside edges connect to the side of the folder.
  - The layout is left to right. The entry point of a program is on the left, and the files that it imports are to its right.
  - A folder shows first as a tree map, with each file sized by its bytes on disk. "See as code" shows the cards of the code.
  - Two kinds of edge. Dependency edges come from the imports of each file, read with tree-sitter, and the layout follows them. Language-server edges (definition, uses, calls) appear only when you click a symbol.
  - Lenses highlight types or members, and fold the lines that are not shown.
- The public page v3.codecanvas.app (read 2026-12-09). Any public GitHub repository opens at `v3.codecanvas.app/<owner>/<repo>`, with no install. The browser downloads the files from GitHub. The page connects to an engine only on the same machine (`ws://127.0.0.1` or `localhost`). It takes no command from its address.
- The npm package `code-canvas-engine` 3.2.0 has the licence `UNLICENSED`. This means all rights are reserved: it does not mean free to use. It gives no API and no embed terms.
- A pricing page (read 2026-12-09, not re-checked): public repositories are free; local folders and private repositories need the Pro plan.

## Overlap check

Checked on 2026-12-09 against `origin/dev` at `776a96769`. This is a keyword search (`canvas`, `code map`, `tree map`, `dependency graph`, `tree-sitter`), not a full read.

- ownership.md: projects-and-builds-plan.md owns the Projects list and page (PRO-001 to PRO-071). It has no code map.
- register.md and deferred.md: no item found.
- The project page has a tab Code (a file browser). The map would be a second view of the same files.

## Narrowest version, and when to stop

- Narrowest version: a button "Open in Code Canvas" on the project page of a public repository. It opens `v3.codecanvas.app/<owner>/<repo>` in the browser. No code of Code Canvas, no engine, no account.
- Next, if the operator uses the button: a map of our own for one repository. The node that has a clone reads the imports with tree-sitter. A layout library (for example ELK, which lays out boxes in boxes from left to right) places the files. The client draws it. No language server in the first version.
- Stop if: the operator does not use the link for a month, or a map of our own costs more than the Projects redesign that it extends.

## Open questions

- Is a link out to a site of another vendor acceptable for a private repository? (Code Canvas then needs the Pro plan of the operator, and the code goes to a browser page of that vendor.)
- Does the map read the code on a node (a clone that Anima has) or in the browser from GitHub?
- Is the map a tab of the project page, or the zoomed-in end of the groups-and-projects surface of the list?

## Reviews

- 2026-12-09: written. A coding session read the public guide and the public page. It also looked, for design only, at how the shipped engine is built. It did not decode the private protocol and copied nothing. The decision is to link to Code Canvas and never to embed it, take its protocol apart or reuse its code.

## Source text

"Was thinking of something like Code Canvas https://www.codecanvas.app/guide being embeded in but leave that as an extension idea."

"for the code canvas stuff this is the link https://v3.codecanvas.app/ with this npx code-canvas-engine as the NPX engine"

"grouping should be way cooler. thinking of more like having all of the projects appear as folders and maybe like a transparent folder so there's a box with other smaller boxes inside of it that represent the projects that are in that category group. something like a finder but more transparent."
