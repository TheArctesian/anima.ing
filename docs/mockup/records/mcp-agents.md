# The record of the mockup mcp-agents/index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [mcp-agents/index.html](../mcp-agents/index.html)
- Owner: [cli-mcp-plan.md](../../plans/cli-mcp-plan.md) Section 12 (MCP-039; task MI4)
- Screens: The Settings section "MCP" of [mcp](../../../apps/client/src/lib/mcp)
- State: Proposed
- Compared: `77c86f681` (2026-12-25), the switch of MCP-025 by pictures of the built client with sample tools at 1440 and 390 pixels; the rest at `30da68ba8` (2026-12-02), by reading the Svelte layout and both mockup frames: the configuration state is Configured with a neutral dot; the MCP connection result and Check connection control are separate from the agent rows. Installed visual comparison remains open in HT-231.
- Differences: MCP-025 adds the switch "Ask before destructive actions" above the tool groups, in the application and in the mockup. MI7 adds the connection check below the title and permission note in the application; the mockup shows it below the title. The check states that it is not proof of an external agent connection. Built as drawn: the title, "Set up all", one row for each agent with its state and its button, the sentence about the permissions, and the list of what a change touches with its two buttons. Different: the rows are hairline rows, not a table on a raised card with column names; a row does not say "by its own command" or "writes its config file" (the list before the change says it); the count "5 on this computer" is not shown; a refused agent has its reason under its row. The operator asked for the function (R-257) and did not see this drawing. The agents, the paths and the states are samples. WIN2 now uses the same coding-agent setup and tool-permission layout on Windows; the interim permissions-only frame was removed. Visual comparison remains open under HT-074.
