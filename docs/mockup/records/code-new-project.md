# The record of the mockup code-new-project/index.html

- Mockup: [code-new-project/index.html](../code-new-project/index.html)
- Owner: TC9 of [agent-threads.md](../../proposals/agent-threads.md)
- Screens: [add-project](../../../apps/client/src/lib/code/add-project), [draft](../../../apps/client/src/lib/code/draft)
- State: New project and Git URL are built. Human acceptance remains Open in HT-156 and HT-199.
- Compared: `47db36efc3730be6123c0b34fa3e30c07db9afdb` (2026-12-05). Compared the production Code draft at 720 and 1440 px with a synthetic runner in WebKit. New project validates the name and shows the chosen destination. Clone Git repository validates and labels the Git URL. Cancel returns to the draft. The same draft shows the selected provider’s model discovery status and accepts keyboard Retry. Prior comparison at `cd015a377` (2026-11-24), source comparison of the New project and Git URL forms, their fields, destination, actions and recovery copy. The application uses the same modal for both forms.
- Differences: The reference shows idle and refused New project forms and the idle Git URL form. The application adds progress and prevents dismissal during preparation. The shared modal handles focus and scrolling. Rendered desktop acceptance stays in the human checks.
