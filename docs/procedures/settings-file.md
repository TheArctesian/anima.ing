# Edit settings in a file

Version: 1. Date: 2026-12-02. Status: Built; live desktop check open.

Open Settings, choose Appearance, then choose **Open settings file**. The page shows
the path. The desktop app uses `$XDG_CONFIG_HOME/anima/settings.json`, or
`~/.config/anima/settings.json` when `XDG_CONFIG_HOME` is not set. This is separate
from the command line's `config.json`. Do not put passwords or tokens in this file.

On the first start, the app copies its current appearance and Code preferences to
the file. A change through those graphical controls also writes the file. After
editing the file, choose **Reload settings**. An invalid file stays unchanged; the
page shows an error so that you can correct it.

Example of local preferences:

```json
{
  "version": 1,
  "appearance": {
    "theme": "system",
    "motion": "system"
  },
  "code": {
    "width": "comfortable",
    "contrast": 100,
    "fontSize": 14
  },
  "hubs": {}
}
```

Keep the palette and font identifiers that the app writes when you choose them in
the graphical controls. An omitted local field uses its default. Unknown local
fields and values are refused. Code width is `comfortable`, `wide` or `full`;
contrast is 100, 150 or 200; font size is a whole number from 14 to 20.

## Shared hub settings

Choose **Export hub settings** to copy the current notification defaults and
retention periods into `hubs`, under the exact address of the signed-in hub. The
export does not include notification channel credentials. Edit the exported values,
then choose **Apply hub settings**. Reloading local preferences does not apply hub
settings. Applying uses the current signed-in account and the hub's permissions.

These values affect all devices on that hub. Shorter retention periods can delete
older records at the next daily run. Only the entry for the current hub address is
applied; entries for other hubs stay in the file. Export replaces the current hub's
entry with its current values, so export before editing, not after.

The notification fields are `certificateDays` and `template` (`title` and `body`).
Certificate days must be one to five whole numbers from 1 to 365, largest first,
without duplicates. Use the template placeholders shown in Settings > Notifications.
Retention keys are `HEARTBEATS`, `METRICS`, `EVENTS` and `DELIVERIES`. Use whole days
within the limits shown by the hub. An omitted retention key is not changed.

The app validates all supplied fields before its first write to the hub. The hub
operations are separate: if a later operation fails, the page says how many settings
were already applied. Correct the cause and retry. The file is not a continuous
policy: edits made by another client remain in effect until you apply this file again.

Other settings, including notification channels, accounts, API keys, remote-access
consent and stay-awake state, retain their existing controls. Their credentials and
trust decisions are not part of this file. The browser and phone do not read this
computer's configuration folder.
