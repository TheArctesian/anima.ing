# The record of the mockup anima-os-signin.html

- Mockup: [anima-os-signin.html](../anima-os-signin.html)
- Owner: [spare-computer-os.md](../../proposals/spare-computer-os.md) OS3-R7
- Screens: [native sign-in](../../../os/console/signin.py)
- State: Implemented; awaiting live-account and operator acceptance
- Compared: `4a6d6c5f9` (2026-12-13), OS3-R26: the header holds no confirm code on either page; the code box is the only copy (offscreen Qt assertions in test_signin_layout.py). Previous: `275d768b3` (2026-12-12), OS3-R25: header of the code page unchanged; the web page has no confirm-code label; the toggle reads 'Use my phone instead' (offscreen Qt assertions in test_signin_layout.py; its 640 × 480 fit check fails in this environment on the unchanged HEAD too). Previous: `a0ee3c239` (2026-12-06). Compared the centered panel and copy rows by source. The native Qt view fit at 1280×800, 800×1280 and 640×480. ZXing decoded the full synthetic URL from the rendered window at 1×, 1.25× and 2× scale. Both copy actions, return to the isolated browser and clearing the QR and link passed. HT-127 remains Open for the physical phone check.
- Differences: The mockup uses a static synthetic URL and QR pattern. The native QR size uses the available room after measuring the controls. Shorter displays can scroll to reach the copy actions. The local sign-in browser uses the isolated QtWebEngine profile.
