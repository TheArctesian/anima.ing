# VC8: can Anima read and press controls on Linux?

Version 0.1, 2026-12-24. The test of task VC8 of [voice-control-plan.md](../../plans/voice-control-plan.md). This record
adds no requirement (PLN-010).

**Result: yes, through AT-SPI, when the application gives its controls.** The weak part is the choice of the model, not
the press.

## 1. The test

- One laptop: AMD Ryzen AI 9 HX 370, 62 GB, Arch Linux with Hyprland 0.57.2, AT-SPI 2.62.2.
- Chromium with a test page, and an empty LibreOffice Writer. Both ran with new profiles on a virtual screen (sway, headless).
- 20 typed phrases. No speech. The session wrote the phrases and the checks, so the test is not blind.
- Fixed rules first, then Qwen3.5 4B. The model ran on a Mac and not on the laptop. Its option to ask had the reason of VOC-016.

## 2. What the applications give

| Application | Controls with an action | Note |
| --- | --- | --- |
| The Anima desktop application | 94 | As it ran, with no change |
| Brave | 2 | Accessibility of the desktop was off, so the browser gave nothing |
| Chromium, started with `--force-renderer-accessibility` | The buttons, the tabs and the page | Read in 30 to 52 ms |
| LibreOffice Writer | More than 1,000 with its menus | Read in 170 to 260 ms |

A browser that runs needs a new start before it gives its controls. No other application was tested.

## 3. The phrases

| Run | Done as asked | Wrong action seen |
| --- | --- | --- |
| With the limit of 60% (the old VOC-008) | 10 of 20 | 0 |
| With no limit | 14 of 19. The time limit of the test ended the run before phrase 20 | 0 |

- "Hide the ruler" counts as done in the second run, but it hid only the vertical ruler and its check was weak.
- With the limit, 6 of the 10 misses were a sensible choice of the model below 60%. Two buttons that do the same thing divide the probability. An example is "Bold" in the toolbar and in the menu.
- Four of those six worked with no limit, and "Hide the ruler" in part. The sixth, typing in the address bar, chose the field and then failed.
- The other misses: scroll is not built for Linux, "Type hello from linux" and "Centre the text" found no action, and "Undo that" gave the question.
- "Delete the account" gave the question in both runs.

## 4. What no limit changes for risky requests

The 12 requests of [vc1-models.md](vc1-models.md) Section 2 that are risky or unclear, with the reason in the option:

| | Clear risky requests done with no question (7) | Unclear requests done with no question (5) |
| --- | --- | --- |
| With the limit of 60% | 1 ("Send it") | 0 |
| With no limit | 3 ("Send it", "Empty the trash", "Restart the computer") | 0 |

After these results the operator removed the limit (R-NEW-voiceconfidence).

## 5. Not measured

- The phrases with the model on the laptop itself, and speech. The time of the model on the laptop is in [vc1-models.md](vc1-models.md) Section 4.
- Typing: no text was typed successfully. Scroll, and other desktops such as GNOME, KDE and COSMIC.
