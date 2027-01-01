# The record of the mockup routes/domains.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [routes/domains.html](../routes/domains.html)
- Owner: [hosted-applications-plan.md](../../plans/hosted-applications-plan.md), tasks H353 to H357 (HOST-076; OD-HOST-147)
- Screens: The section Routes of Hosting (`/hosting/routes`): [application-routes](../../../apps/client/src/lib/application-routes). It replaces the list, the certificates and Add a route of [routes/index.html](../routes/index.html); the other frames of that drawing stay with their own record
- State: Approved by the operator on 2027-01-01 ("Build it"), third pass. It follows the published screens of Nginx Proxy Manager 2: one panel with a table (source, destination, SSL, access, status, a menu for each row) and a dialog to add, in the frame and the colours of Anima. The hub cannot edit a route or switch it off, so the menu has neither
- Compared: `8a36b11683` (2027-01-01), H355. WebKit with a synthetic hub and made-up domains, at 1440 px (dark and light), 1280 px (dark) and 390 px (dark and light): the five lists, the page before a connection, a token that stopped, the records of a domain, the details of a route, the menu, and the dialogs to add a route, connect, manage the account, add a record and review a change. HT-NEW-routespage holds the check with a real account
- Compared: `efea968b23` (2027-01-01), H355, after the security review. The same states and widths in WebKit. The review of a change shows the TTL and what visitors see on both sides, who asked, and the exact domain when there are two; the dialog of the token names each right. The drawing has the same words
- Differences: The search and the choice of the machine come before Show, as in each list of Hosting. The foot of the table gives the words and Refresh of the present page. The access of a new route is two buttons, not a list. A list beside the details of a route shows cards, as on a phone. A refused token shows as a bar in the panel, so that the other accounts stay readable
