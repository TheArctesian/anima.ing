# Redesign Anima, screen by screen

You are the lead product designer for Anima. Redraw the interface of the desktop and phone application as finished screens on a design board. Change layout, blocking, hierarchy and motion as far as you need to. Write no application code.

## 1. What Anima is

Anima is a hub for the machines a person runs: laptops, servers, tablets, a rack somewhere. It shows which machine is up, why one is not, and gets the person into it by SSH, RDP, VNC or a web page. It also runs coding agents on those machines (Code), hosts applications on them (Hosting), and holds projects, a library and a VPN.

One person uses it many times a day, mostly for a few seconds: is everything all right, and if not, what do I do? The second use is long and focused: a remote session, or a conversation with an agent. Design for those two rhythms.

## 2. What to fix first

The parts are tidy on their own and do not add up. Layout and blocking are the main fault: pages have no shared structure, everything has the same weight, and healthy things are as loud as broken ones. Work in this order, and do not polish a later level before the earlier one holds:

1. **Blocking.** What regions does the page have, how large is each, and why?
2. **Hierarchy.** What is read first, second, third?
3. **Rows and components.** One way to draw each thing.
4. **Colour and type.** Only to support the three above.
5. **Motion.** Only to explain a change.

## 3. Fixed

- Every function on the current screens stays reachable. You may move, merge, rename or hide it one level deeper. List each one you moved.
- Light and dark are equal. Draw both.
- Desktop at 1440 x 900, checked at 1100 wide. Phone at 390 x 844. Phone targets are at least 44 px, desktop targets at least 24 px.
- Text reaches 4.5:1 contrast. A state is never shown by colour alone: it has a word.
- Credentials are never shown. Host key and certificate warnings stay as clear as they are now.
- Titles are one compact line. No small label above a title, and no icon, dash and label in a row.
- Words are plain and short. No "coming soon" on a working page.
- Anima OS (the installer, console and sign-in of the operating system) is out of scope.

## 4. Open

Page structure, navigation, grid, density, row design, type scale, spacing, corner radius, colour roles, surface steps, iconography, the globe, the log bar, the number of tabs and pages, and every motion. The current tokens are the starting point, not a limit. If you change one, change it for the whole product and say so.

## 5. Method

1. Study the current screens on the board, light and dark, desktop and phone. Every note below has a code; the same code is under the screen it belongs to.
2. Settle the shared system first (section 6). Prove it on three screens: Devices, a device page and a Code conversation.
3. For those three, draw **three directions that differ in structure**, not in colour: for example a quiet list, a control room, and a page built round the one thing that needs attention. Say in two sentences what each gives up.
4. Stop there for a choice.
5. Carry the chosen direction through every screen in section 7, then the states, then motion.

Use real content: 11 machines, one down for 49 minutes with the reason "no push received", one with its disk at 88 %, long names, IPv6 addresses. Also draw 1 machine and 60 machines. Never use placeholder text.

## 6. The shared system

Decide these once. Each decision must hold on every screen.

- **S1. Page header.** Ten desktop pages share a 20 px title, but Library uses 28 px bold and Builds 24 px bold. On the phone there are four sizes: 20, 24, 28 and 36 px. The title sits anywhere from 32 to 91 px from the top. *Direction:* One header component: one title size per form factor, one baseline, actions always at the right, never a second look.
- **S2. Toolbar and filters.** Search, filters, sort, view switch and refresh are drawn differently on every page. Devices has three control rows, Projects two, Hosting two, Library wraps its last button alone onto a second line. *Direction:* One toolbar row: search, filters, then sort and view at the right. What does not fit goes in one menu, not a second row.
- **S3. Segmented controls.** At least five looks for "pick one": raised white segment, tinted segment, outlined pills, underlined tabs, and outlined buttons (Books, Films). *Direction:* Two patterns only: tabs change the page, a segment changes the view.
- **S4. Buttons and controls.** Hand-drawn buttons outnumber the shared one: 590 raw button tags beside the shared FormButton. Controls are 17 to 44 px high on one page (Devices has seven heights). *Direction:* Two control heights on desktop (28, 32) and one on the phone (44). Every button from one component.
- **S5. Browser defaults.** Unstyled browser parts show through: blue underlined "Logs" in the log bar, a grey "Manage" button in Account, native file pickers and the blue "Extensions" link on the phone VPN page. *Direction:* Remove every browser default. Links use the accent; file pickers become a button and a file name.
- **S6. Lists and tables.** Devices, Hosting machines, Applications, Projects, Checks, Sessions and Logs are seven separate list designs with their own row height, column heads and dividers. *Direction:* One list: name, state, facts, action, in that order, on a shared column grid. Each screen chooses its columns only.
- **S7. Blocking and density.** Content hugs the top left and leaves half the window empty (Settings, Logs, Checks, Storage), while Devices squeezes its list into 510 px. Nothing decides how a page fills its width. *Direction:* Three page templates: list, list with inspector, and document (one readable column). Every screen picks one.
- **S8. Surfaces and contrast.** In light mode the page is #EEEFF1 and cards are white with no border, so blocks barely separate. The bar and the page are nearly the same grey. *Direction:* Give each surface one job. Separate regions by a clear step in tone or a hairline, never both and never neither.
- **S9. Text sizes.** Interface text is mostly 12, 13 and 14 px at the same weight, so names, values and captions read as one grey texture. *Direction:* Three clear levels per row: the name, the one number that matters, everything else quiet.
- **S10. Navigation bar.** Nine entries in two groups with equal weight. The hub name is a row that looks like a page. "System VPN" uses a text glyph where the others use icons. *Direction:* Group by task, show the hub as identity at the top, and keep Settings and Extensions apart at the foot.
- **S11. Dialogs.** Dialogs open in different places: Add device and Leave hub at the top edge, Library and sign-in dialogs in the middle, Hosting as a side panel. Widths and close buttons differ. Some have an empty band above their buttons. *Direction:* One dialog position and three widths. A side panel is only for inspecting an item in a list.
- **S12. Loading.** Devices, Logs and the device page show white blocks, Hosting shows an empty table head, Projects shows nothing at all. *Direction:* Every page shows the shape of its own content while it loads, in a quiet tone.
- **S13. Errors and offline.** One lost hub is shown four ways: a red card in the bar, a centred icon with Retry, plain text with Retry beside it, and a red side line in forms. Several appear at once. Opening Projects while the hub fails shows Devices instead. *Direction:* One place says the hub is away. Pages keep their last data, dimmed and dated, instead of being replaced by an error.
- **S14. Empty states.** Empty pages differ in place, tone and size, and many offer no next step ("No events", "No drives yet", "No sessions yet"). *Direction:* One empty state: what belongs here, and the one action that fills it.
- **S15. Phone touch targets.** On the phone, Hosting, Projects, Library and Extensions keep desktop controls: all 26 controls on Hosting Applications and all 25 on Projects are under the 44 px minimum. *Direction:* Redraw these pages for touch. Rows are the target; secondary actions go behind one menu.
- **S16. Phone tab bar.** Six tabs with small labels. Hosting has no tab at all, and Library takes one before Code. *Direction:* At most five tabs. Choose them by how often a person reaches for the phone.

Deliver: the three page templates with their measures, the type and space scale, the surface steps in both themes, and one sheet with each component in all its states (rest, hover, pressed, focus, selected, disabled, loading, error).

## 7. Screens

### 7.1 Devices

*Question it answers:* is everything all right, and if not, what do I open?

*Screens:* Devices, list with map, Devices, list without map, Devices, grid, Sort menu, Tags menu, Site menu, Set location, Log panel open, Live sessions, Bar collapsed, No match, No devices, Add device, Enroll another device.

- **D1. Device row.** The uptime percentage runs into the CPU column. Name, status and metrics sit at three different heights, so no line can be followed across. *Direction:* One baseline per row and fixed columns. Uptime gets its own column.
- **D2. Heartbeat bars.** Ten full green bars are the loudest thing on the page and drown out the one device that is down. *Direction:* A healthy device is nearly silent. Colour appears only where something is wrong.
- **D3. Warning triangle.** Most rows carry the same orange triangle, so it signals nothing. The cause is only in a tooltip. *Direction:* Say the cause in words, once, and only when the person can act on it.
- **D4. Globe.** The globe takes half of the page, is nearly white on white in light mode, and opens facing away from most devices. *Direction:* Draw two options: a map beside the list that earns its space, and a full-width list with the map as its own view.
- **D5. Controls above the list.** Three rows of controls come before the first device: the header, the filters and the map row. *Direction:* One row. Map controls live on the map.
- **D6. Sort menu.** The open Sort menu is covered by the map row, which hides its first choice. *Direction:* Menus always draw above page controls.
- **D7. Set location.** A wide form with two long consent lines and five fields opens over the list and pushes it down. *Direction:* Set a place from the device itself, or by dropping a pin. Consent belongs in Settings.
- **D8. Grid view.** Tiles repeat the row at a larger size and a lone problem tile leaves an empty column. *Direction:* Either give the grid a purpose (a wall display) or remove it.
- **D9. Log bar.** A strip along the bottom of every desktop page repeats Logs, with its own link style, counters and a second set of filters when open. *Direction:* Decide between a page and a panel. If it stays, it is one quiet line.
- **D10. Phone Devices, top.** A bare location-sharing checkbox, "Needs you", "Failed job history" and "Needs a look" all come before the first device. "Needs you" and "Needs a look" say the same thing. *Direction:* Problems first, as one group. Everything else moves off this page.
- **D11. Phone device row.** Five lines of small text and an SSH button on every row, so only four devices fit. *Direction:* Two lines: name and state, then the reason or the one busy metric. The row opens the device.
- **D12. Add device.** The dialog opens with "Turn on automatic enrollment", a sentence about revoking access, then two equal choices. *Direction:* Ask one question: this computer or another one?

*Done when:* the machine that is down is found in under a second in a still picture, one line can be followed from name to action, and at least twelve machines fit at 1440 x 900.

### 7.2 Device page

*Question:* what is this machine's condition, and how do I get in?

*Screens:* Overview, Overview, device down, Overview, the hub, Overview, metrics off, Overview, seven days, Ways in, Storage, Checks, Check history, Add check, Edit check, Containers, Images, Sessions, Logs, Settings, Device not found.

- **P1. Device header.** Name, status, warning, address, Connect and Edit spread over three lines, with the way in as a small split button named after a protocol. *Direction:* State the condition in one sentence and make the way in the main object of the page.
- **P2. Overview, metrics.** A row of tiles repeats what the charts below say. Three charts of nearly flat lines fill the page. *Direction:* One chart area with a metric switch, or small lines inside the tiles. Not both.
- **P3. Overview, facts column.** Status is said four times: header, "1 of 1 checks passing", the Status group and the Checks group. *Direction:* Say it once in the header. Use the column for what is specific to this machine.
- **P4. Overview without metrics.** With no metrics a third of the page is empty between the chart card and Storage. *Direction:* Blocks close up. Missing metrics become one line with the step that turns them on.
- **P5. Tabs.** Seven tabs, and most hold one small table on an empty page (Checks, Sessions, Logs, Storage). *Direction:* Merge what is short into the overview. Keep tabs for deep content.
- **P6. Checks.** One check per thin row with three icon-only actions far away at the right edge. *Direction:* Show the history of the check in the row; put the actions beside its name.
- **P7. Containers.** Two levels of tabs, two filters, sort, search, two links and a main button stand above a table that may hold one line. *Direction:* Read first: what runs here. Controls appear when there is something to control.
- **P8. Device settings.** A single form more than two screens tall, with toggles, text fields and danger zones in one flow. *Direction:* Group by question: identity, ways in, monitoring, limits. Delete stands apart.
- **P9. Phone device tables.** The sessions table and the container links run off the right edge of the phone. *Direction:* Tables become stacked rows on the phone. Nothing scrolls sideways by accident.
- **P10. Battery reading.** The device page shows a dash for battery while the list shows 100 %. *Direction:* Same value everywhere, or the reason it is missing.
- **P11. Label spacing.** On the hub page the CPU tile reads "CPUof its processors". *Direction:* Fix the missing space.

*Done when:* condition, reason and way in are readable without scrolling, no fact is said twice, and no tab holds one line of content.

### 7.3 Code

*Question:* which conversation needs me, and what does it want?

*Screens:* Thread list, Shelves open, Archived, Conversation, Approval with a diff, Thread menu, Starting, New thread, folder notice, New thread, refused, Rename, Remove a thread, Older program running, Program not running, Mention list, Command list, Wide text, 18 px, Choose a workspace, Project and agent, Managed computer, Session details, Run on the hub, Hub sign-in, New bot, Bot, Bot schedule, New bot, narrow window, Import bots, Review imported bots, New session, Where a session runs.

- **C1. Code shell.** The bar collapses to icons, a second row of small icons sits above the thread list, and the page no longer looks like the rest of the app. *Direction:* Keep one shell. Code changes the content, not the frame.
- **C2. Thread list.** Titles are cut to a few letters by the controls beside them. Needs you, Bots, Sessions, Working, Settled and Archived compete in a 230 px column. *Direction:* The title wins the row. Show state as one mark; reveal actions on hover.
- **C3. No thread open.** The largest area of the page says only "No thread is open". *Direction:* Open on the composer, with the threads that need an answer beside it.
- **C4. Conversation.** The text column is narrow, turns are far apart and nothing marks where a turn starts. The diff and its approval look like body text. *Direction:* Give a turn, a tool run and an approval three distinct shapes. The approval is the loudest.
- **C5. New thread.** Project, computer, New project, a notice and an error stack round the composer. *Direction:* The composer is the page. Choices sit inside it as one line.
- **C6. Phone Code.** Code on the phone has its own language: black round buttons, large radii and a 36 px title. *Direction:* Pick one language for the phone. If Code is the better one, move the other pages to it.
- **C7. Phone new bot.** A bot form of many chips, menus and long paragraphs fills several screens. *Direction:* Three steps: what it does, where it runs, when it starts.

*Done when:* a thread title is readable in the list, an approval is the first thing seen in its conversation, and Code looks like the same product as Devices.

### 7.4 Hosting

*Question:* what runs, where, and does anything need me?

*Screens:* Applications, Docker not read, Applications, Application, full page, One container, Containers, Machines, Machine, Machine readiness, Machine storage, Catalogue, empty, Catalogue, one entry, Storage, Docker not read, Storage, Storage item, Volume, Routes, Route panel, Route, full page, Certificates, Routes, empty, Add a route, Domain, Model library, Hugging Face, Projects, Project panel, Build, Build, full page, Install history, Copies. Changes and approvals: Deploy Compose, no machine, Deploy Compose, from docker run, Deploy Compose, syntax fault, Deploy Compose, from a repository, Deploy Compose, review, Deploy Compose, result, Go back to earlier images, Remove an application, Application removed, Container action, retry, Restart a container, Applied source, Recorded configuration, Compare a restart policy, Application history, Install, review, Install, finished, Recover installs, Catalogue settings, Catalogue settings, review, Threshold change, Private route, review, Private route, receipt, New route, review, DNS check, review, Remove a route, Route removal, approval, Add a model repository, Clean up a machine, Application log.

- **H1. Hosting navigation.** Hosting adds a second bar beside the first, so 445 px go to navigation. Projects and Builds appear in both. *Direction:* One level of navigation at a time. Draw a version where the main bar turns into the Hosting bar.
- **H2. Applications.** When Docker cannot be read, the same sentence repeats for every machine and fills the table. *Direction:* One notice that counts the machines and offers the fix. The table shows applications only.
- **H3. Status summary.** Counts, "Not read", "Read 0 s ago", three text links and an attention line sit above the table in several colours. *Direction:* One line: what runs, what needs you.
- **H4. Machines.** Rows are 65 px tall and list "Not read" and zeros. "Docker not checked" is orange on every healthy machine. *Direction:* Unknown is quiet. Show a count only when it is known and not zero.
- **H5. Machine page.** A long page of nine sections, mostly empty, with bold right-aligned sentences as values. *Direction:* Lead with what runs on it. Fold readiness into one state with its next step.
- **H6. Review and receipt pages.** Every approval is a card of identifiers: request, route, machine and device numbers in full, with the actual change among them. *Direction:* Say the change as a sentence, what it affects, then the approval. Identifiers go under Details.
- **H7. Inspector panel.** The application panel is a narrow column several screens long, and the same facts also appear in a full page. *Direction:* The panel answers "is it all right and what can I do". Everything else is the full page.
- **H8. Deploy Compose.** File, environment, docker run, checks, links and a review share one tall dialog. *Direction:* A page with two clear steps: write, then review.
- **H9. Storage.** Large brown and teal blocks draw volumes by size in colours that mean nothing elsewhere. *Direction:* Use one neutral scale. Mark only what can be removed.
- **H10. Phone Hosting.** The applications table keeps its columns, so the text breaks into a strip one word wide. *Direction:* A list of applications with a state. Machines that cannot be read become one notice.
- **H11. Routes.** The state of a route is spread over DNS proof, connector, answer, certificate and traffic, each with its own mark. *Direction:* One verdict per route, and the first step that is not done.

*Done when:* one navigation shows at a time, an approval can be explained aloud from the screen alone, and a missing reading never looks like a fault.

### 7.5 Projects, Library, Extensions, Builds, Agent usage

*Screens:* Projects, grid, Projects, list, Projects by group, Select projects, Left out, Project not found, Library, books, Library, films, Add book, Import and connections, Scan books, Extensions, grid, Extensions, list, Builds, Agent usage.

- **O1. Project tiles.** Each tile keeps a blank band for a commit chart that is empty, and "Imported" and "Leave out" repeat on every tile. *Direction:* A row per project: name, last deploy, where it runs. Draw activity only when there is some.
- **O2. Projects by group.** Five identical Git marks, large and red, are the only thing on the page. *Direction:* A mark must tell projects apart, or not be there.
- **O3. Project detail panel.** A third column repeats the selected tile and stays when nothing is chosen. *Direction:* Open it on selection only.
- **O4. Library.** A shelf of books opens as a wall of outlined filter buttons over an empty page. *Direction:* Covers first. Filters appear once there is something to filter.
- **O5. Library dialogs.** Add book, Import and Scan show many empty fields and native file pickers at once. *Direction:* Start with the ISBN or a photo; show the fields already filled.
- **O6. Extensions.** Seven of eleven cards are "Coming soon" with a grey placeholder picture. *Direction:* Show what works. Put what is coming in one quiet line.
- **O13. Builds.** A release form with a full-width button, a dashed box and no list of releases. *Direction:* Lead with the releases; the form is an action.
- **O14. Agent usage.** Opens as a very large, empty dialog over Devices, at its own address. *Direction:* Make it a page, or a small panel in Code.

### 7.6 Settings

*Screens:* Account, Plan and billing, Hub, Devices on the link, Notifications, Default check settings, Data retention, Remote access, Stay awake, Appearance, Local models, App and tools, MCP, Code appearance, Code shortcuts, Code notifications, Integrations, API keys, Runner capabilities, Add channel, Edit channel, Delete channel, Create API key, Invite device, Leave this hub, Command-line sign-in.

- **O7. Settings index.** Twenty entries with icons in four groups, beside the main bar, and one short section at a time. *Direction:* Fewer, longer sections grouped by question. Search stays.
- **O8. Settings rows.** Label and control are far apart, each control has its own width, and saving works three ways: at once, one Save per row, one Save per page. *Direction:* One row pattern and one saving rule.
- **O9. Phone Settings.** Sections are a strip of chips that scrolls sideways; the chosen one is often out of sight. *Direction:* A plain list of sections that opens a page each.

### 7.7 Logs and System VPN

*Screens:* Logs, Logs, source menu, System VPN, VPN locations, VPN profiles, VPN orders, VPN settings.

- **O10. Logs.** The page has a table, a detail column in larger type than the page title area, and an export button with a sentence for a name. *Direction:* The log lines are the page. Details open in the row.
- **O11. Phone Logs.** The page has no visible title and the last filter is cut off by the search button. *Direction:* Same header as other pages, filters on one line that fits.
- **O12. System VPN.** A different product: starry sky, blue globe, floating card. A failure is small red text under a disabled button. *Direction:* Bring it into the shared templates. State first: connected or not, through where.

### 7.8 Remote sessions

*Screens:* SSH, SSH with files, SSH ended, SSH host key changed, VNC, RDP, RDP sign-in, VNC sign-in, RDP certificate changed, Two sessions. Design the phone versions too; they are missing from the board.

- **O17. Session bar.** Tabs, a tool row and the page header stack above the remote screen. *Direction:* One bar that gets out of the way. The remote screen owns the window.
- **O18. Session ended.** The connection steps stay in the middle of the page in red, with small buttons under them. *Direction:* Say what happened and offer Reconnect as the main action.

### 7.9 Sign in and first run

*Screens:* Welcome, Sign in, One-time code, Sign-in refused, Sign in, hub away, Hub address, Create a hub, Hosted account, Join with an invite.

- **O15. Sign in.** The way in, two other ways in and the hub address stand below one another as equal links. *Direction:* One main way in, one "other ways", and the hub named at the top.
- **O16. Welcome steps.** Each step has its own width, height and place for Back. *Direction:* One fixed frame; only its content changes.

### 7.10 Loading, errors and offline

Draw all three for Devices, a device, Logs, Projects, Hosting and Settings, by the rules S12, S13 and S14.

## 8. Motion

Motion explains where something came from, what changed, or that a touch was felt. Anything else stays still. A quiet page does not move.

- **M1. Changing pages.** A new page replaces the old one at once (ruling R-687). Nothing tells the person whether they went deeper or sideways. *Direction:* Keep it instant for tabs and the bar. Draw one short move for going into an item and back.
- **M2. From row to device.** Opening a device has no link between the row and the page it becomes. *Direction:* Carry the name and the state from the row to the header. Reverse it on the way back.
- **M3. Row height on failure.** A device that goes down grew its row from 60 to 73 px and pushed the rows below it (audit of 20 November; not built). *Direction:* Reserve the space. A state change never moves other rows.
- **M4. Opening a toolbar menu.** Opening a menu scrolled the page by 4 px (same audit; cause not found). *Direction:* Menus never move the page.
- **M5. Reordering tiles.** Tiles travel diagonally up to about 1,000 px when the grid reorders (same audit). *Direction:* Beyond one row, fade out and in at the new place.
- **M6. Code panels.** Code animates padding and grid columns, which the project's own rule MOT-006 forbids because the text reflows on every frame. *Direction:* Set the final layout at once and move the content with a transform.
- **M7. Press feedback.** Of 590 hand-drawn buttons in the code, 221 carry the shared press feedback; the other 369 do not. *Direction:* Every control answers within 100 ms, through the shared button.
- **M8. Reduced motion.** All five components that the November audit found moving against the choice in Settings now follow it on dev. *Direction:* Keep it so: every new motion in the redesign names its reduced form.
- **M9. Loading to content.** Pages without a placeholder (Projects, Hosting) jump from nothing to a full page. *Direction:* Placeholder with the final geometry, then a 200 ms fade. No shift.
- **M10. Live values.** Values update every few seconds across the list, each with its own fade, so a quiet page is never still. *Direction:* Move only a value that changed meaning. Batch the rest without motion.

Start from these values and change them only with a reason:

- Springs, no bounce: menus 0.25 s, most movement 0.35 s, reorder 0.4 s. A bounce (damping 0.8, 0.3 s) only after a drag or a flick.
- Fades: 150 ms out, 200 ms in. Press feedback within 100 ms.
- Move only position, scale and opacity. Never animate width, height or padding.
- Every motion can be interrupted and starts from where the item is now.
- Every motion has a reduced form: a fade, or nothing.

For each motion deliver a strip of four frames (start, one third, two thirds, end), its spring or duration, what it tells the person, and its reduced form. Cover at least: opening a machine and going back, a machine going down, a machine recovering, a reorder, a menu, a dialog, loading to content, an agent asking for approval, and a phone sheet.

## 9. Choices to put to the owner

Draw both, say which you would take, and wait for an answer:

1. The map beside the device list, or the list at full width with the map as its own view. The current lean is the second.
2. Hosting as a second bar, or a main bar that changes when you enter Hosting.
3. Logs as a page, or as a panel under every page.
4. The phone style of Code for the whole phone app, or Code redrawn in the style of the rest.
5. The device grid: kept for a wall display, or removed.

## 10. Hand over

For each screen: light and dark, desktop and phone, the note codes it resolves, what moved and where to, and the measures a developer needs (regions, columns, gaps, type styles, tokens). End with a list of the notes you did not resolve and why.

Check your own work before you show it. Squint at each screen: does one thing stand out, and is it the right thing? Cover the colours: does it still read? Put five screens side by side: are they one product?
