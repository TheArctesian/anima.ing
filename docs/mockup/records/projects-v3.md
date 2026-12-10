# The record of the mockup projects-v3/index.html

One row of the index in [README.md](../README.md) (PLN-019). `bun run quality:register` writes the row from this file.

- Mockup: [projects-v3/index.html](../projects-v3/index.html)
- Owner: [projects-and-builds-plan.md](../../plans/projects-and-builds-plan.md) (PRO-072, PRO-073, PRO-074; tasks PL2 to PL5)
- Screens: The view by group of the Projects list in [projects/desk](../../../apps/client/src/lib/projects/desk) (task PL3)
- State: Approved (operator, 2026-12-09, R-NEW-glassfolders: "yes")
- Compared: `77627cb1f` (2026-12-10), task PL3, from pictures of the screen in Chromium over the synthetic hub at 1280 px in the dark and the light appearance, beside the mockup, and by a mouse drag in the same browser: each group is a glass folder with the logos of its projects inside it and its name and count under it; each project in no group is a box with the logo of its main language, or of git, its name, and the language and the time since the last commit under it; a box dropped on a box makes "New group", which opens with its name selected; a box held over a folder opens it, and a box let go inside it joins the group. WebKit does not start on this computer, so WebKit, the Tauri window and touch are not compared (HT-NEW-glassdrag).
- Differences: The application draws no favicon and no social preview yet (tasks PL4 and PL5): each box shows the logo of its language or of git. The box of a logo is the surface of the appearance, and a logo that is too dark or too light for it brings its own tile (UI-014), where the mockup draws each box light. An open folder is a panel over the folders, with the Rename and Delete of the group head; the mockup draws no Rename or Delete. The select mode shows the list of projects in heads, as before, so that each drop has a way with the keyboard. The mockup draws only the dark appearance and invented projects, because this repository is public.
