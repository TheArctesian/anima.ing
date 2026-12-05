# Record: research pass for Project design and map (XP-14), 2026-12-05

| Item | Value |
| --- | --- |
| Document | A record of one research pass. It adds no requirement and decides nothing (PLN-010). |
| Extension | XP-14 Project design and map: [extensions-plan.md](../../plans/extensions-plan.md) Section 4.2.1; work item [XP-14](../../work-items/extensions/XP-14.md) |
| Date | 2026-12-05 |
| Method | Public pages and public repositories only, read on 2026-12-05. No account, sign-up, trial, form, login or download. |
| Owner of the result | [extensions-plan.md](../../plans/extensions-plan.md) Section 4.2.1 and Section 7 (no open row) |
| Language | ASD-STE100 Simplified Technical English (STE) |

On 2026-12-05 the operator stopped all extension decisions, because the extensions had no research passes.
This record is the research pass for Project design and map. Section 4.2.1 is a draft that is not for a build.
This pass examines four open tools for a project map or a diagram: JSON Canvas, Excalidraw, tldraw and Mermaid.
It also reads the two items that the draft names: Svelte Flow (`@xyflow/svelte`, PRJ-025) and the format of
the Design Tokens Community Group (PRJ-021).

## 1. Rules of this pass

- Public pages and public repositories only. No account was made and nothing was downloaded.
- No price, cost or funding amount is written here (R-434). "Free", "paid" and "needs an account" are the only words of money.
- Licence names are quoted from each repository. This record is not legal advice and does not interpret a licence or terms.
- This record adds no requirement (PLN-010). The owner of each requirement is the plan.

## 2. What was read

| No. | Source | Address | Read on | What it gave |
| --- | --- | --- | --- | --- |
| 1 | Plan Section 4.2.1 and work item XP-14 | [extensions-plan.md](../../plans/extensions-plan.md), [XP-14](../../work-items/extensions/XP-14.md) | 2026-12-05 | PRJ-020 to PRJ-026 (draft) |
| 2 | JSON Canvas repository, licence file (API) | https://github.com/obsidianmd/jsoncanvas | 2026-12-05 | SPDX identifier and title |
| 3 | JSON Canvas specification 1.0 | https://jsoncanvas.org/spec/1.0/ | 2026-12-05 | Nodes, edges, node types, colours |
| 4 | Excalidraw repository, licence file (API) | https://github.com/excalidraw/excalidraw | 2026-12-05 | SPDX identifier and title |
| 5 | Excalidraw JSON schema (the old address redirects here) | https://plus.excalidraw.com/docs/sdk/codebase/json-schema | 2026-12-05 | The `.excalidraw` file and the clipboard format |
| 6 | tldraw repository, licence file (API) | https://github.com/tldraw/tldraw | 2026-12-05 | SPDX identifier and title |
| 7 | tldraw licence page | https://tldraw.dev/community/license | 2026-12-05 | Licence keys for production |
| 8 | Mermaid repository, licence file and docs (API) | https://github.com/mermaid-js/mermaid | 2026-12-05 | SPDX identifier and title; `securityLevel`; architecture diagrams; click links |
| 9 | Mermaid introduction | https://mermaid.js.org/intro/ | 2026-12-05 | Diagram types, the sandbox level |
| 10 | xyflow repository, licence file (API) | https://github.com/xyflow/xyflow | 2026-12-05 | SPDX identifier and title |
| 11 | Svelte Flow home page | https://svelteflow.dev/ | 2026-12-05 | Features, the paid Pro offer |
| 12 | Design Tokens Community Group home page | https://www.designtokens.org/ | 2026-12-05 | The stable version of the format |

## 3. Facts

### 3.1 Formats and libraries for a map

- JSON Canvas 1.0: a file has two optional arrays, `nodes` and `edges`. The node types are `text`, `file`, `link` and `group`.
- Each JSON Canvas node has `id`, `type`, `x`, `y`, `width` and `height`, and an optional `color`. A `link` node has a `url`. A `group` node has an optional `label`.
- A JSON Canvas edge has `id`, `fromNode` and `toNode`, and optional `fromSide`, `toSide`, `fromEnd`, `toEnd`, `color` and `label`.
- A JSON Canvas colour is a hex value or a preset from `"1"` to `"6"`. The format has no field for free metadata.
- Excalidraw: a `.excalidraw` file is plain JSON with `type`, `version`, `source`, `elements`, `appState` and `files`. A separate clipboard format has the type `excalidraw/clipboard`.
- tldraw: the licence page says that, with the default licence, the SDK works in development only. In production it works only with a licence key: a trial key (free), a commercial key (paid) or a hobby key (free with limits).
- The hobby key needs a watermark on the canvas. During a trial, the SDK sends a hash of the key to the servers of tldraw.
- Mermaid: Mermaid makes diagrams from text definitions. Its diagram types include flowchart, sequence, class, entity relationship, C4 and architecture.
- The Mermaid architecture diagram (`architecture-beta`) shows services, groups, junctions and edges of a deployment. The docs say that its syntax can still change in a way that is not backwards compatible.
- A Mermaid flowchart node can have a click event: a callback or a link. The default `securityLevel` is `strict`, which encodes HTML tags and turns clicks off.
- Mermaid `loose` accepts HTML tags and turns clicks on. Mermaid `sandbox` draws in a sandboxed iframe and stops JavaScript.
- Svelte Flow (`@xyflow/svelte`, named by PRJ-025) is a Svelte component for node-based editors. It has custom nodes as Svelte components, edges, MiniMap, Controls, Background, Panel and sub flows.
- The Svelte Flow site also names Svelte Flow Pro, which is paid.

### 3.2 Design tokens (PRJ-021)

- The Design Tokens Community Group is a W3C Community Group. Its home page announces the first stable version of its format, 2025.10.
- The home page does not say whether the format is a Community Group report or a W3C standard. It names no file extension.

## 4. Competitors

| Product | Licence or terms | How it gets the data | What Anima can learn |
| --- | --- | --- | --- |
| JSON Canvas | `obsidianmd/jsoncanvas`: SPDX `MIT`, title "MIT License". | A JSON file that the user draws in a canvas program. | A small open format of nodes and edges. A `link` node carries a `url`; PRJ-024 links a node to a deployment or a device. |
| Excalidraw | `excalidraw/excalidraw`: SPDX `MIT`, title "MIT License". | A JSON file of elements and app state that the user draws. | One document holds the whole drawing, so one saved revision (PRJ-025) can be one document. |
| tldraw | `tldraw/tldraw`: SPDX `NOASSERTION`, title "tldraw license". In production the SDK needs a licence key (Section 3.1). | A canvas SDK in React. | Record only. The plan names Svelte Flow, not tldraw. |
| Mermaid | `mermaid-js/mermaid`: SPDX `MIT`, title "The MIT License (MIT)". | Text in a file or in Markdown. | A map as text in the repository can change with the code. Click links are off by default for text that is not trusted. |
| Svelte Flow (`@xyflow/svelte`) | `xyflow/xyflow`: SPDX `MIT`, title "MIT License". Svelte Flow Pro: paid. | A Svelte component; the program keeps the nodes and edges. | PRJ-025 names it. Custom nodes are Svelte components, so a node can show a live state colour (PRJ-024). |

## 5. Risks

- tldraw needs a licence key in production, and its trial sends a hash of the key to tldraw.
- The Mermaid architecture diagram is in beta, and its syntax can change.
- With `loose`, Mermaid accepts HTML tags and click links in the text. Text from a repository is not trusted text.
- JSON Canvas has no metadata field. A link from a node to an Anima device or a deployment (PRJ-024) has only `url` or the node text.
- Svelte Flow Pro is paid. The draft names the library, not the Pro offer.
- The DTCG home page does not state the status of its stable format. PRJ-021 names "the W3C Design Tokens format".

## 6. Open decisions

No open row of Section 7 names this extension. Section 4.2.1 is a draft that is not for a build.

Questions for the launch brief (ENG-012):

- Does the map keep its own format, or does it import and export JSON Canvas?
- How does a map node name its link to a deployment, a Neon project, the Hostinger VPS or an Anima device (PRJ-024), if the file format has no metadata field?
- Does the map accept a Mermaid `architecture-beta` text from the repository? Which `securityLevel` does it use?
- Which version of the DTCG format does the token import read (PRJ-021)?
- Does PRJ-025 use only the free part of Svelte Flow?

## 7. Not verified

- The file format of tldraw (not read).
- A `link` field on Excalidraw elements (the schema page does not name one).
- Whether the DTCG stable version 2025.10 is a Community Group report.
- A function of Svelte Flow that saves and restores a flow (the home page does not name one).
