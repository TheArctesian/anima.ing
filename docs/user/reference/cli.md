# CLI commands

This page lists each command of the `anima` command line, with its arguments and its flags.

Do not edit this page: it is generated from the help text of `anima`. Run `anima <command> --help`, or `anima help <command>`, to see the same text in a terminal.

Each command also takes `-h` or `--help` (print the help) and `-V` or `--version` (print the version), and the global flags below.

## Global flags

| Argument or flag | Description |
| --- | --- |
| `--json` | Print JSON with the hub's field names; errors as JSON on standard error |
| `--no-input` | Never ask a question; fail and name the flag that is missing |
| `--yes` | Answer yes to every confirmation, such as a delete |
| `--hub <ORIGIN>` | The hub origin, such as https://hub.anima.ing (before contexts and ANIMA_HUB) |
| `--context <NAME>` | The context to use instead of the current one |

## anima job

Work assigned by the hub

## anima job list

List work and its placement reasons

| Argument or flag | Description |
| --- | --- |
| `--first <FIRST>` | Default: `50`. |
| `--after <AFTER>` |  |
| `--state <STATE>` | Values: `queued`, `claimed`, `preparing`, `running`, `finishing`, `done`, `failed`, `stopped`. |

## anima job get

Show a job and the bounded tail of its log

| Argument or flag | Description |
| --- | --- |
| `<ID>` |  |

## anima job stop

Stop queued work or ask its holder to stop it

| Argument or flag | Description |
| --- | --- |
| `<ID>` |  |

## anima job device-work

Set whether the hub gives work to one device

| Argument or flag | Description |
| --- | --- |
| `<DEVICE_ID>` |  |
| `<ON>` | Values: `true`, `false`. |

## anima job project-devices

Replace one project's complete device allowlist for secret-bearing work

| Argument or flag | Description |
| --- | --- |
| `<PROJECT_ID>` |  |
| `<DEVICE_IDS>...` | You can give it more than once. |

## anima job project-machine

Pin unnamed work to one device. Omit the device to remove the pin

| Argument or flag | Description |
| --- | --- |
| `<PROJECT_ID>` |  |
| `<DEVICE_ID>` |  |

## anima job device-excluded

Set whether a device is excluded from unnamed work

| Argument or flag | Description |
| --- | --- |
| `<DEVICE_ID>` |  |
| `<EXCLUDED>` | Values: `true`, `false`. |

## anima device

Devices (list, get, create, update, delete, wake, test, metrics, uptime, credential, trust)

## anima device os-update

Check, stage, activate or roll back a signed Anima OS update

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or exact name |
| `<ACTION>` | Values: `status`, `check`, `download`, `activate`, `rollback`. Default: `status`. |
| `--confirm-restart` | Confirm that activation or rollback restarts the device |
| `--review-revision <REVIEW_REVISION>` | The selected action's review revision from the device's update status |

## anima device list

List devices, with filters and pages

| Argument or flag | Description |
| --- | --- |
| `--status <STATUS>` | Only devices with this status; repeat for more than one Values: `up`, `down`, `degraded`, `maintenance`, `unknown`. You can give it more than once. |
| `--tag <TAG>` | Only devices with this tag; repeat for more than one You can give it more than once. |
| `--name <NAME>` | Only devices whose name holds this text (any case) |
| `--site <SITE>` | Only devices at this site, by name or ID |
| `--sort <SORT>` | The order: name, status (worst first) or uptime (lowest first) Values: `name`, `status`, `uptime`. Default: `name`. |
| `--limit <LIMIT>` | Devices per page, 1 to 200 Default: `50`. |
| `--after <AFTER>` | Start after this cursor (from the previous page) |
| `--all` | Every page, not only the first |

## anima device get

Show one device by ID or exact name

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima device create

Add a device to a site

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | The device's name |
| `--site <SITE>` | The site, by name or ID Required. |
| `--host <HOST>` | The address or DNS name the hub reaches the device at Required. |
| `--no-default-check` | Do not add the default ICMP check |
| `--kind <KIND>` | The kind of device, such as server or router |
| `--os <OS>` | The operating system Values: `linux`, `macos`, `windows`, `ipados`, `other`. |
| `--tag <TAGS>` | A tag; repeat for more than one You can give it more than once. |
| `--mac-address <MAC_ADDRESS>` | The MAC address for Wake-on-LAN, such as aa:bb:cc:dd:ee:ff |
| `--metrics-source <METRICS_SOURCE>` | Where metrics come from (an agent is set by `anima agent enrol`) Values: `none`, `ssh`. |
| `--session-limit <SESSION_LIMIT>` | The most live sessions at once |
| `--ssh-enabled <SSH_ENABLED>` | Whether SSH is on (`--ssh-*` flags send the whole SSH group) Values: `true`, `false`. |
| `--ssh-port <SSH_PORT>` |  |
| `--ssh-username <SSH_USERNAME>` |  |
| `--ssh-auth <SSH_AUTH>` | Values: `password`, `private-key`. |
| `--rdp-enabled <RDP_ENABLED>` | Whether RDP is on (`--rdp-*` flags send the whole RDP group) Values: `true`, `false`. |
| `--rdp-port <RDP_PORT>` |  |
| `--rdp-username <RDP_USERNAME>` |  |
| `--rdp-domain <RDP_DOMAIN>` |  |
| `--rdp-security <RDP_SECURITY>` | Values: `any`, `nla`, `nla-ext`, `tls`, `vmconnect`, `rdp`. |
| `--rdp-ignore-certificate <RDP_IGNORE_CERTIFICATE>` | Values: `true`, `false`. |
| `--rdp-resize-method <RDP_RESIZE_METHOD>` | Values: `display-update`, `reconnect`. |
| `--rdp-audio-out <RDP_AUDIO_OUT>` | Values: `true`, `false`. |
| `--rdp-microphone <RDP_MICROPHONE>` | Values: `true`, `false`. |
| `--rdp-shared-drive <RDP_SHARED_DRIVE>` | Values: `true`, `false`. |
| `--vnc-enabled <VNC_ENABLED>` | Whether VNC is on (`--vnc-*` flags send the whole VNC group) Values: `true`, `false`. |
| `--vnc-port <VNC_PORT>` |  |
| `--vnc-username <VNC_USERNAME>` |  |
| `--transfer-upload <TRANSFER_UPLOAD>` | Whether files may be uploaded in a session Values: `true`, `false`. |
| `--transfer-download <TRANSFER_DOWNLOAD>` | Values: `true`, `false`. |
| `--transfer-copy <TRANSFER_COPY>` | Values: `true`, `false`. |
| `--transfer-paste <TRANSFER_PASTE>` | Values: `true`, `false`. |

## anima device update

Change a device's name, address, tags or access settings

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `--site <SITE>` | Move the device to this site, by name or ID |
| `--name <NAME>` | The new name |
| `--host <HOST>` | The new address or DNS name |
| `--maintenance <MAINTENANCE>` | Put the device in or out of manual maintenance Values: `true`, `false`. |
| `--clear-tags` | Remove every tag (`--tag` replaces them with the ones given) |
| `--kind <KIND>` | The kind of device, such as server or router |
| `--os <OS>` | The operating system Values: `linux`, `macos`, `windows`, `ipados`, `other`. |
| `--tag <TAGS>` | A tag; repeat for more than one You can give it more than once. |
| `--mac-address <MAC_ADDRESS>` | The MAC address for Wake-on-LAN, such as aa:bb:cc:dd:ee:ff |
| `--metrics-source <METRICS_SOURCE>` | Where metrics come from (an agent is set by `anima agent enrol`) Values: `none`, `ssh`. |
| `--session-limit <SESSION_LIMIT>` | The most live sessions at once |
| `--ssh-enabled <SSH_ENABLED>` | Whether SSH is on (`--ssh-*` flags send the whole SSH group) Values: `true`, `false`. |
| `--ssh-port <SSH_PORT>` |  |
| `--ssh-username <SSH_USERNAME>` |  |
| `--ssh-auth <SSH_AUTH>` | Values: `password`, `private-key`. |
| `--rdp-enabled <RDP_ENABLED>` | Whether RDP is on (`--rdp-*` flags send the whole RDP group) Values: `true`, `false`. |
| `--rdp-port <RDP_PORT>` |  |
| `--rdp-username <RDP_USERNAME>` |  |
| `--rdp-domain <RDP_DOMAIN>` |  |
| `--rdp-security <RDP_SECURITY>` | Values: `any`, `nla`, `nla-ext`, `tls`, `vmconnect`, `rdp`. |
| `--rdp-ignore-certificate <RDP_IGNORE_CERTIFICATE>` | Values: `true`, `false`. |
| `--rdp-resize-method <RDP_RESIZE_METHOD>` | Values: `display-update`, `reconnect`. |
| `--rdp-audio-out <RDP_AUDIO_OUT>` | Values: `true`, `false`. |
| `--rdp-microphone <RDP_MICROPHONE>` | Values: `true`, `false`. |
| `--rdp-shared-drive <RDP_SHARED_DRIVE>` | Values: `true`, `false`. |
| `--vnc-enabled <VNC_ENABLED>` | Whether VNC is on (`--vnc-*` flags send the whole VNC group) Values: `true`, `false`. |
| `--vnc-port <VNC_PORT>` |  |
| `--vnc-username <VNC_USERNAME>` |  |
| `--transfer-upload <TRANSFER_UPLOAD>` | Whether files may be uploaded in a session Values: `true`, `false`. |
| `--transfer-download <TRANSFER_DOWNLOAD>` | Values: `true`, `false`. |
| `--transfer-copy <TRANSFER_COPY>` | Values: `true`, `false`. |
| `--transfer-paste <TRANSFER_PASTE>` | Values: `true`, `false`. |

## anima device delete

Delete a device with its credentials, checks and history

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima device wake

Send a Wake-on-LAN packet from the site's relay

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima device test

Test whether the hub can reach a device and sign in

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `--protocol <PROTOCOL>` | Which access to test Values: `ssh`, `rdp`, `vnc`. Default: `ssh`. |

## anima device metrics

Show a device's metric series

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `--range <RANGE>` | How far back Values: `hour`, `day`, `week`. Default: `hour`. |
| `--watch` | Print each new reading until interrupted, instead of the series |

## anima device watch

Print each status change of the devices until interrupted

| Argument or flag | Description |
| --- | --- |
| `--device <DEVICE>` | Only this device, by ID or exact name |

## anima device uptime

Show a device's uptime over a window

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `--window <WINDOW>` | How far back Values: `day`, `week`, `month`, `year`. Default: `day`. |

## anima device credential

Store or clear the credentials the hub signs in with

## anima device credential set

Store a password or private key, from a prompt, standard input or a file

## anima device credential set ssh

The SSH password or private key

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `--private-key` | The secret is a private key (PEM), not a password. It needs `--from-file` |
| `--from-file <PATH>` | Read the password or key from this file, or from standard input for `-`. The file must be mode 0600 and yours. Without it, a password is asked for at the terminal |
| `--ask-passphrase` | Ask for the key's passphrase at the terminal |
| `--passphrase-file <PATH>` | Read the key's passphrase from this file, under the same rules as `--from-file` |

## anima device credential set rdp

The RDP password

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `--from-file <PATH>` | Read the password from this file, or from standard input for `-`. The file must be mode 0600 and yours. Without it, the password is asked for at the terminal |

## anima device credential set vnc

The VNC password

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `--from-file <PATH>` | Read the password from this file, or from standard input for `-`. The file must be mode 0600 and yours. Without it, the password is asked for at the terminal |

## anima device credential clear

Clear a stored credential

## anima device credential clear ssh

The SSH credential

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima device credential clear rdp

The RDP credential

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima device credential clear vnc

The VNC credential

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima device trust

Accept a host key or certificate by its fingerprint

## anima device trust accept-host-key

Trust the SSH host key with this fingerprint

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `<FINGERPRINT>` | The SHA-256 fingerprint of the key, as `anima device test` shows it |

## anima device trust accept-certificate

Trust the RDP or VNC server certificate with this fingerprint

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `<FINGERPRINT>` | The SHA-256 fingerprint of the certificate, as `anima device test --protocol rdp\|vnc` shows it |
| `--protocol <PROTOCOL>` | The protocol whose certificate is being accepted Values: `rdp`, `vnc`. Default: `rdp`. |

## anima device lease

Request and manage test devices for Code

## anima device lease list

List device leases visible to this token

## anima device lease android-offers

List fresh Android emulator image and hardware profile pairs

## anima device lease watch

Watch the current status and changes of one lease

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The lease ID |

## anima device lease request

Request a test device from the hub

| Argument or flag | Description |
| --- | --- |
| `--request-id <REQUEST_ID>` | Reuse this ID to retry the same request safely Required. |
| `--platform <PLATFORM>` | Values: `ios`, `android`. Required. |
| `--kind <KIND>` | Values: `simulator`, `emulator`, `test-phone`. Required. |
| `--runtime <RUNTIME>` | The iOS runtime from inventory or the image from `android-offers` |
| `--device-type <DEVICE_TYPE>` | The iOS type from inventory or the matching profile from `android-offers` |
| `--phone <PHONE>` | The enrolled test phone's ID |

## anima device lease renew

Extend the exact generation of a lease

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The lease ID |
| `--generation <GENERATION>` | Required. |

## anima device lease release

End the exact generation of a lease and queue cleanup when needed

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The lease ID |
| `--generation <GENERATION>` | Required. |

## anima device lease phone-cleanup-receipt

Read the itemized cleanup receipt of a returned test phone

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The lease ID |
| `--generation <GENERATION>` | Required. |

## anima device lease confirm-phone-cleanup

Confirm cleanup before a returned test phone is available again

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The lease ID |
| `--generation <GENERATION>` | Required. |
| `--receipt <RECEIPT>` | The receipt ID shown by phone-cleanup-receipt Required. |

## anima device test-phone

Manage explicitly selected test phones

## anima device test-phone list

List phones already enrolled on this account

## anima device test-phone enroll

A lease may install apps and create files on this test phone. Returning it removes the apps and files added by that lease.

| Argument or flag | Description |
| --- | --- |
| `--node <NODE>` | Required. |
| `--selection <SELECTION>` | The expiring selection printed on the enrolled node Required. |
| `--request-id <REQUEST_ID>` | Reuse this ID to check the exact same confirmation Required. |

## anima device test-phone remove

Remove enrollment and end leases of this phone

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The stable ID shown by test-phone list |

## anima device screen-sharing

Set up VNC on a Linux device with a password that nobody types, or show the setup

## anima device screen-sharing set-up

Ask the device's daemon to set up its VNC server with a new password

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name. A Linux device with an enrolled daemon |
| `--wait` | Wait until the daemon has answered and the setup is no longer PENDING |
| `--timeout <TIMEOUT>` | How many seconds --wait waits for the daemon Default: `120`. |

## anima device screen-sharing status

Show the last setup of a device and its VNC settings

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima site

Sites (list, create, set-wake-relay)

## anima site list

List sites

## anima site create

Add a site

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | The site's name |
| `--subnet <SUBNET>` | The site's network, such as 10.10.0.0/24 Required. |

## anima site set-wake-relay

Choose the device that sends Wake-on-LAN packets at a site

| Argument or flag | Description |
| --- | --- |
| `<SITE>` | The site, by name or ID |
| `--device <DEVICE>` | The device that sends the packets, by name or ID |
| `--clear` | Give the site no wake relay |

## anima tag

Tags (list)

## anima tag list

List every tag in use

## anima web

Web interfaces of devices (list, create, update, delete, suggestion, accept-certificate)

## anima web list

List a device's web interfaces

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima web create

Add a web interface to a device

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `--url <URL>` | The address, such as `https://nas.lan:8443/` (the hub reads the host and port from it) Required. |
| `--label <LABEL>` | The label; the URL's host when left out |
| `--open-in <OPEN_IN>` | Where it opens; the Anima tab when left out Values: `anima-tab`, `system-browser`. |

## anima web update

Change a web interface's address, label or place to open

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The web interface's ID (`anima web list <device>`) |
| `--url <URL>` | The new address, such as `https://nas.lan:8443/` |
| `--label <LABEL>` | The new label |
| `--open-in <OPEN_IN>` | Where it opens Values: `anima-tab`, `system-browser`. |

## anima web delete

Delete a web interface

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The web interface's ID (`anima web list <device>`) |

## anima web suggestion

Take or turn down a suggested web interface

## anima web suggestion accept

Make the suggestion a web interface

| Argument or flag | Description |
| --- | --- |
| `<CHECK>` | The ID of the check the suggestion came from |

## anima web suggestion dismiss

Stop suggesting it

| Argument or flag | Description |
| --- | --- |
| `<CHECK>` | The ID of the check the suggestion came from |

## anima web accept-certificate

Pin a web interface's certificate by its fingerprint

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The web interface's ID (`anima web list <device>`) |
| `<FINGERPRINT>` | The SHA-256 fingerprint of the certificate, as the hub reported it |

## anima model

The model library (list, show, add, alias, source) and the copies on the machines (pull, remove, copies)

## anima model list

List the models of the library with their variants

## anima model show

Show one model by its name, alias or name:tag, with its files and SHA-256 values

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | The model's name, an alias, or name:tag |

## anima model add

Read a Hugging Face repository of an approved organisation into the library

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The Hugging Face repository, organisation/name, such as unsloth/Qwen3-8B-GGUF |
| `--name <NAME>` | The model name; by default the hub makes one from the repository name |
| `--untrusted` | Confirms a repository of an organisation that is not on the trusted list (`anima model source list`). Its files are not checked by a trusted publisher |

## anima model search

Search Hugging Face: the approved organisations, or with --community each owner

| Argument or flag | Description |
| --- | --- |
| `<TEXT>` | The words to find; none lists the most popular Default: ``. |
| `--sort <SORT>` | The order, largest or newest first Values: `downloads`, `likes`, `trending`, `newest`. Default: `downloads`. |
| `--community` | Look at each owner of Hugging Face, not only the approved organisations (the hub setting must be on: anima model community on) |
| `--first <FIRST>` | At most this many repositories, 1 to 50 Default: `30`. |

## anima model featured

List the featured repositories of Anima

## anima model community

Show or set whether a search can look at each owner of Hugging Face (off by default)

| Argument or flag | Description |
| --- | --- |
| `<STATE>` | Turn the community search on or off; none shows the setting Values: `on`, `off`. |

## anima model alias

Point an alias, such as coder, at a model

| Argument or flag | Description |
| --- | --- |
| `<ALIAS>` | The alias, such as coder or fast |
| `<MODEL>` | The model's name, an alias, or name:tag |

## anima model key

The model key of the model address (show, rotate, revoke)

## anima model key show

Print the model key, made by the hub at the first request, with its version

## anima model key rotate

Make a new model key. The old key works for one more hour

## anima model key revoke

Make a new model key and end the old key at once

## anima model address

Register, run or revoke the local model address

## anima model address register

Give this computer a model-address credential for one enrolled device

| Argument or flag | Description |
| --- | --- |
| `--device <DEVICE>` | Required. |

## anima model address run

Run the local service in the foreground

| Argument or flag | Description |
| --- | --- |
| `--port <PORT>` | Default: `7342`. |
| `--daemon-home <DAEMON_HOME>` | The configured home of the same-user model daemon, when it uses a private home |

## anima model address revoke

Revoke the device credential at the hub and remove the local copy

| Argument or flag | Description |
| --- | --- |
| `--device <DEVICE>` | Required. |

## anima model source

The approved organisations of the sources (list, add, mode)

## anima model source list

List the approved organisations

## anima model source add

Add an organisation to the approved list

| Argument or flag | Description |
| --- | --- |
| `<ORGANISATION>` | The Hugging Face organisation, such as bartowski |

## anima model source mode

Show or set how the publisher of a base model joins the list: base-model (a person who adds a model approves its publisher) or by-hand

| Argument or flag | Description |
| --- | --- |
| `<MODE>` | Values: `base-model`, `by-hand`. |

## anima model pull

Pull a variant name:tag to a machine: it downloads and verifies the files

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `<MODEL>` | The variant, name:tag, such as qwen3:8b-q4_k_m |

## anima model remove

Remove the copy of a variant from a machine

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `<MODEL>` | The variant of the copy, name:tag |

## anima model copies

List the copies on the machines, with their state and the progress of a pull

## anima model found

List the models that the machines found where Ollama, LM Studio or Hugging Face keeps them

## anima model find

Ask a machine to read its found models again

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima model use

Use a found model where it is: the machine checks its files at each load

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `<MODEL>` | The found model: its key, or the name that its tool shows |

## anima model fit

Whether each variant fits each machine: on its GPU, partly in its system memory, or on its CPU, and at which context

| Argument or flag | Description |
| --- | --- |
| `<MODEL>` | The model's name, an alias, or name:tag for one variant |
| `--device <DEVICE>` | Only this device: its ID or its exact name |
| `--context <CONTEXT>` | The tokens of context; the default is 8192, or the context of the model when it is smaller |

## anima model pin

Pin a copy: its machine keeps it loaded, and loads it again when it gets the memory back

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `<MODEL>` | The variant of the copy, name:tag |
| `--idle-seconds <IDLE_SECONDS>` | Seconds with no use before the machine unloads the copy, 60 to 86400 (default 900) |

## anima model unpin

Unpin a copy: its machine unloads it after its idle seconds with no use

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `<MODEL>` | The variant of the copy, name:tag |
| `--idle-seconds <IDLE_SECONDS>` | Seconds with no use before the machine unloads the copy, 60 to 86400 (default 900) |

## anima model validate

Validate a loaded copy: its machine sends a fixed request and the hub records the answer

| Argument or flag | Description |
| --- | --- |
| `<COPY>` | The ID of the copy, as anima model copies gives it |

## anima model combinations

List the combinations of a variant, a runtime and a machine, with their state

## anima daemon

Metrics daemons (status, enrol, revoke, need)

## anima daemon install

Enrol this computer and install its daemon after hosted browser approval

| Argument or flag | Description |
| --- | --- |
| `--computer <COMPUTER>` | The same computer name used for browser approval |

## anima daemon status

Show whether a device's daemon is reporting

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima daemon enrol

Make a one-time code that enrols the daemon on a device

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima daemon revoke

Revoke a device's daemon token

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima daemon need

Say what a device's daemon waits for from a person (keychain), or clear it (none)

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `<NEED>` | What the daemon waits for, or `none` Values: `keychain`, `none`. |

## anima capability

What devices can run: their tools and build targets (list)

## anima capability list

List each device's tools, build targets, architecture and system version

| Argument or flag | Description |
| --- | --- |
| `--tool <TOOL>` | Only devices where this tool is usable, for example cargo or claude |
| `--target <TARGET>` | Only devices with this Rust build target, for example aarch64-apple-darwin |

## anima compute

Model compute on the devices: the device policy of each node (policy show, policy set)

## anima compute policy

The device policy of each node (show, set)

## anima compute policy show

Show the device policy of each device, or of one, and whether it takes model work now

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | Only this device: its ID or its exact name |

## anima compute policy set

Change the named values of the device policy of a device

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `--memory-share <MEMORY_SHARE>` | The largest part of the usable memory that models may use, 1 to 100 percent |
| `--disk-share <DISK_SHARE>` | The largest part of the free disk that model files may use, 1 to 100 percent |
| `--quiet-hours <QUIET_HOURS>` | Quiet hours as HH:MM-HH:MM, for example 22:00-07:00; needs --time-zone |
| `--time-zone <TIME_ZONE>` | The IANA time zone of the quiet hours, for example Europe/London |
| `--no-quiet-hours` | Removes the quiet hours |
| `--mains-only <MAINS_ONLY>` | Model work only on mains power: true or false Values: `true`, `false`. |
| `--idle-only <IDLE_ONLY>` | No new model work while the operator is active at the device: true or false Values: `true`, `false`. |

## anima code

Code sessions on this computer and managed `AnimaOS` nodes

## anima code node

Control managed Code on an enrolled `AnimaOS` node through the hub

## anima code node login

Sign in to the provider in this workspace; closing the command cancels sign-in

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` |  |
| `<WORKSPACE>` |  |
| `--provider <PROVIDER>` | Values: `codex`, `claude`. Default: `codex`. |
| `--generation <GENERATION>` | Required. |

## anima code node workspace

Prepare and manage an owned workspace on an enrolled node

## anima code node workspace delete

Delete stopped or never-started workspace files after releasing its builds and contexts

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` |  |
| `<WORKSPACE>` |  |
| `--request <REQUEST>` | Reuse only with the identical action after an unconfirmed submission |
| `--generation <GENERATION>` | Required. |
| `--confirm` | Confirm permanent removal of this workspace's files Required. |

## anima code node workspace list

List this person's workspace lifecycle records and node availability

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` |  |

## anima code node workspace status

Read a lifecycle receipt; unresolved never means safe to repeat

| Argument or flag | Description |
| --- | --- |
| `<REQUEST>` |  |

## anima code node workspace prepare

Prepare persistent, quota-limited storage; does not start an agent

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` |  |
| `<WORKSPACE>` |  |
| `--request <REQUEST>` | Reuse only with the identical action after an unconfirmed submission |
| `--storage-gib <STORAGE_GIB>` | Default: `8`. |
| `--repository <REPOSITORY>` | GitHub owner/repository allowed by the node |
| `--commit <COMMIT>` | Full commit SHA to check out on first start |
| `--repository-id <REPOSITORY_ID>` | Connected Projects repository ID for a private checkout |

## anima code node workspace start

Start the next exact workspace generation within hosting-first admission limits

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` |  |
| `<WORKSPACE>` |  |
| `--request <REQUEST>` | Reuse only with the identical action after an unconfirmed submission |
| `--generation <GENERATION>` | Required. |
| `--memory-mib <MEMORY_MIB>` | Default: `1024`. |
| `--cpu-millis <CPU_MILLIS>` | Default: `500`. |
| `--tasks <TASKS>` | Default: `256`. |

## anima code node workspace stop

Stop all work in this exact generation, retaining persistent files

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` |  |
| `<WORKSPACE>` |  |
| `--request <REQUEST>` | Reuse only with the identical action after an unconfirmed submission |
| `--generation <GENERATION>` | Required. |

## anima code node workspace reconcile

Reconcile an uncertain generation against the node runtime without relaunching it

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` |  |
| `<WORKSPACE>` |  |
| `--request <REQUEST>` | Reuse only with the identical action after an unconfirmed submission |
| `--generation <GENERATION>` | Required. |

## anima code node preview

Manage short-lived, private development-port grants. Open them in the Code app

## anima code node preview list

List this person's live grants for a managed workspace

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` |  |
| `<WORKSPACE>` |  |

## anima code node preview create

Grant ten minutes of access to a workspace loopback port, without opening a browser

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` |  |
| `<WORKSPACE>` |  |
| `--generation <GENERATION>` | Required. |
| `--port <PORT>` | Default: `3000`. |
| `--endpoint <ENDPOINT>` | Reuse only for the same destination after an unconfirmed submission |

## anima code node preview close

Revoke this person's grant and its active preview connections

| Argument or flag | Description |
| --- | --- |
| `<ENDPOINT>` |  |

## anima code node workspaces

List workspace identities, generations, enablement and live readiness

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` |  |

## anima code node enable

Allow new Code commands in an offered workspace; --off revokes queued delivery

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` |  |
| `<WORKSPACE>` |  |
| `--off` |  |

## anima code node status

Read a command receipt. Unresolved does not mean it failed to execute

| Argument or flag | Description |
| --- | --- |
| `<REQUEST>` |  |

## anima code node start

Start Codex or Claude in the managed project directory

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | Enrolled device name or ID |
| `<WORKSPACE>` |  |
| `--generation <GENERATION>` | Required. |
| `--request <REQUEST>` | Reuse this ID only with the same command when retrying a lost submission |
| `--program <PROGRAM>` | Values: `codex`, `claude`. Default: `codex`. |
| `--mode <MODE>` | Values: `full-access`, `accept-edits`, `ask`. Default: `full-access`. |
| `--model <MODEL>` |  |
| `--prompt-file <PROMPT_FILE>` | UTF-8 prompt file, or - for standard input; never put secrets in shell history Required. |

## anima code node send

Send a prompt to the exact thread in this workspace generation

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | Enrolled device name or ID |
| `<WORKSPACE>` |  |
| `<THREAD>` |  |
| `--generation <GENERATION>` | Required. |
| `--request <REQUEST>` | Reuse this ID only with the same command when retrying a lost submission |
| `--prompt-file <PROMPT_FILE>` | Required. |

## anima code node answer

Answer the exact approval request displayed in the Code transcript

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | Enrolled device name or ID |
| `<WORKSPACE>` |  |
| `<THREAD>` |  |
| `<APPROVAL>` |  |
| `<DECISION>` | Values: `allow`, `deny`. |
| `--generation <GENERATION>` | Required. |
| `--request <REQUEST>` | Reuse this ID only with the same command when retrying a lost submission |

## anima code node interrupt

Interrupt a turn while keeping its thread available

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | Enrolled device name or ID |
| `<WORKSPACE>` |  |
| `<THREAD>` |  |
| `--generation <GENERATION>` | Required. |
| `--request <REQUEST>` | Reuse this ID only with the same command when retrying a lost submission |

## anima code node stop

End the thread's program and its children

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | Enrolled device name or ID |
| `<WORKSPACE>` |  |
| `<THREAD>` |  |
| `--generation <GENERATION>` | Required. |
| `--request <REQUEST>` | Reuse this ID only with the same command when retrying a lost submission |

## anima code git

Read or change the Git worktree of a thread on this computer

| Argument or flag | Description |
| --- | --- |
| `--thread <THREAD>` | ID from `anima agents running` Required. |
| `--repository <REPOSITORY>` | Name of the repository as it appears in the thread's worktree path Required. |

## anima code git status

Show branch, upstream, changed files and settings that need acceptance

## anima code git ask-remote

Read the current branch at the accepted remote without fetching objects

## anima code git checkpoints

List checkpoints, oldest first

## anima code git changes

Show patches and counts. The default is the uncommitted changes

| Argument or flag | Description |
| --- | --- |
| `--turn <TURN>` | Compare this turn's checkpoint with the one before it |
| `--whole-thread` | Compare the first and last checkpoints of the thread |
| `--ignore-whitespace` | Ignore whitespace in the comparison |

## anima code git revert

Restore the files at a checkpoint

| Argument or flag | Description |
| --- | --- |
| `<TURN>` |  |

## anima code git restore-preview

Preview a file-only restore, leaving the conversation and checkpoints unchanged

| Argument or flag | Description |
| --- | --- |
| `<TURN>` |  |

## anima code git restore-files

Apply a reviewed file-only restore

| Argument or flag | Description |
| --- | --- |
| `<TURN>` |  |
| `--preview <PREVIEW>` | Required. |
| `--checkpoint <CHECKPOINT>` | Required. |

## anima code git undo-restore

Undo the last file restore while the worktree still matches it

| Argument or flag | Description |
| --- | --- |
| `<RECEIPT>` |  |

## anima code git commit

Commit the snapshot shown by `changes`. Without --file, commit every file in it

| Argument or flag | Description |
| --- | --- |
| `-m, --message <MESSAGE>` | Required. |
| `--reviewed <REVIEWED>` | Snapshot from `changes` for this worktree Required. |
| `--file <FILES>` | Commit this path. Repeat to select more paths You can give it more than once. |
| `--new-branch <NEW_BRANCH>` | Commit on a new branch with this name |

## anima code git push

Push the branch without force

| Argument or flag | Description |
| --- | --- |
| `--allow-default-branch` | Allow pushing the default branch. Use only after checking the branch and remote |

## anima code git preview-push

Preview the exact commit, branch and destination without contacting the remote

## anima code git confirm-push

Push a reviewed branch to its reviewed destination

| Argument or flag | Description |
| --- | --- |
| `<REVIEW>` |  |

## anima code git pr

Print the address of the pull request page for a pushed branch

## anima code git linked-pull-request

Show the existing pull request linked to this worktree

## anima code git remove

Save a private ref and move the full worktree to a recovery directory

## anima code git forget

Discard checkpoints strictly before this turn

| Argument or flag | Description |
| --- | --- |
| `<BEFORE>` |  |

## anima code git trust

Accept only the Git settings identified by the digest shown in `status`

| Argument or flag | Description |
| --- | --- |
| `--shown <SHOWN>` | The acceptance digest from the status you reviewed Required. |

## anima code remote

Start, control and inspect threads on an enrolled device

## anima code remote targets

Show currently advertised device, project, folder and program pairs

## anima code remote launch-result

Look up a launch and its first command ID

| Argument or flag | Description |
| --- | --- |
| `<LAUNCH>` |  |

## anima code remote command-result

Look up the receipt of a delivered or pending command

| Argument or flag | Description |
| --- | --- |
| `<COMMAND>` |  |

## anima code remote control

Read the current control offer of a connected thread

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |

## anima code remote start

Start a thread and reserve its first prompt. Read `AgentThreadStartInput` JSON from stdin

## anima code remote prompt

Send a prompt. Read `AgentThreadPromptInput` JSON from stdin

## anima code remote answer

Answer the exact live request. Read `AgentThreadAnswerInput` JSON from stdin

## anima code remote stop

Stop a turn or end a process. Read `AgentThreadStopInput` JSON from stdin

## anima code usage

Sum the sessions, prompts, tool calls and tokens of Claude Code and Codex, with an estimate of their cost

| Argument or flag | Description |
| --- | --- |
| `--device <DEVICE>` | Only this device: its ID or its exact name |
| `--source <SOURCE>` | Only this program Values: `claude-code`, `codex`. |
| `--repository <REPOSITORY>` | Only this repository, as host/owner/name (github.com/owner/name) |
| `--since <SINCE>` | The first UTC day, YYYY-MM-DD; 29 days before --until when not given |
| `--until <UNTIL>` | The last UTC day, YYYY-MM-DD, included; today when not given |
| `--days <DAYS>` | The number of days that end on --until (or today), 1 to 366 |
| `--by <BY>` | Sum by these, repeated or separated by commas; device and source when not given Values: `device`, `source`, `model`, `repository`, `day`. You can give it more than once. |

## anima code sessions

List the single sessions of Claude Code and Codex that the daemons counted, the newest use first, with their sums and an estimate of their cost

| Argument or flag | Description |
| --- | --- |
| `--device <DEVICE>` | Only this device: its ID or its exact name |
| `--source <SOURCE>` | Only this program Values: `claude-code`, `codex`. |
| `--repository <REPOSITORY>` | Only this repository, as host/owner/name (github.com/owner/name) |
| `--since <SINCE>` | The first UTC day, YYYY-MM-DD; 29 days before --until when not given |
| `--until <UNTIL>` | The last UTC day, YYYY-MM-DD, included; today when not given |
| `--days <DAYS>` | The number of days that end on --until (or today), 1 to 366 |
| `--limit <LIMIT>` | The most sessions to list, 1 to 200 Default: `50`. |

## anima code threads

List the sessions of Claude Code and Codex on this computer as threads, the last changed first. Reads the files of this user; sends nothing to the hub

| Argument or flag | Description |
| --- | --- |
| `--program <PROGRAM>` | Only the threads of this program Values: `claude-code`, `codex`. |
| `--limit <LIMIT>` | The most threads to show, the last changed first (1 to 500) Default: `30`. |
| `--device <DEVICE>` | List threads shared by this connected device |
| `--hub` | List shared threads across connected devices |
| `--after <AFTER>` | Resume a hub list using its page cursor |

## anima code thread

Show one thread of this computer: the prompts, the replies, the reasoning and the tool calls with their results

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The ID of the thread, as `anima agents threads` shows it (8 characters at least) |

## anima code hub-thread

Read a connected thread and its initial transcript

| Argument or flag | Description |
| --- | --- |
| `<ID>` |  |

## anima code watch-hub-thread

Stream a connected thread starting after an acknowledged sequence

| Argument or flag | Description |
| --- | --- |
| `<ID>` |  |
| `--after <AFTER>` | Default: `0`. |

## anima code start

Start Claude Code or Codex in a folder of this computer as a new thread, through the thread runner of the daemon. Full access is the default: the program asks nothing

| Argument or flag | Description |
| --- | --- |
| `<PROMPT>` | The first prompt |
| `--program <PROGRAM>` | Values: `claude-code`, `codex`, `grok`. Required. |
| `--folder <FOLDER>` | The folder the agent works in: an absolute folder of this computer Required. |
| `--mode <MODE>` | Values: `full-access`, `accept-edits`, `ask`, `plan`. Default: `full-access`. |
| `--model <MODEL>` |  |
| `--effort <EFFORT>` |  |
| `--speed <SPEED>` | A speed of the model other than the standard one, from `anima agents models` |
| `--program-path <PROGRAM_PATH>` | A different copy of the program than the first on the PATH of your login, such as the copy of an application. The runner takes only a copy that it finds itself |
| `--worktree` | Run the thread in a new worktree of its own of the repository at `--folder`, on a new branch; your checkout does not change (TH116) |
| `--base <BASE>` | The branch or commit that the worktree starts from (the current one when not named) |

## anima code send

Send a prompt to a thread that this computer runs

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |
| `<TEXT>` | The prompt: to the running turn, or as a new turn |
| `--attach <FILE>` | A file to send with the prompt; give it again for each file. An image (png, jpeg, gif, webp) is at most 10 MiB, a different file at most 50 MiB You can give it more than once. |
| `--skill <NAME>` | A project or system skill listed for this Codex thread. Give it again for each skill You can give it more than once. |

## anima code queue

Queue a prompt for a thread that this computer runs: it goes as the next turn when the turns before it ended well. Change, drop or send a queued prompt now

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |
| `<TEXT>` | The prompt that waits; with `--replace`, its new words |
| `--replace <REPLACE>` | Give the queued prompt with this ID new words, as `anima agents running --json` shows it |
| `--drop <DROP>` | Take the queued prompt with this ID out of the queue |
| `--send <SEND>` | Send the queued prompt with this ID now: into the running turn, or as the next turn |

## anima code set

Change the model, the effort or the mode of a thread that this computer runs

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |
| `--model <MODEL>` | The model of the next turns: an alias or a full name |
| `--effort <EFFORT>` | The effort of the next turns (Codex only: Claude Code refuses it after the start) |
| `--mode <MODE>` | The mode of the next turns (plan is Claude Code only) Values: `full-access`, `accept-edits`, `ask`, `plan`. |
| `--speed <SPEED>` | The speed of the next turns, from `anima agents models`, or `default` (Codex only) |

## anima code approve

Answer a request of a thread: allow (the default), deny, allow for the session, or choose the answers of a question

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |
| `<REQUEST>` | The ID of the request, as `anima agents watch` shows it |
| `--deny <DENY>` | Deny, with this message to the agent |
| `--for-session <FOR_SESSION>` | Allow, and send back the session rule at this place of the request (0 is the first) |
| `--choose <CHOOSE>` | The answer to a question, as KEY=CHOICE; once for each choice You can give it more than once. |

## anima code interrupt

Stop the running turn of a thread; the program stays

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |

## anima code compact

Ask Codex to compact the context of a thread. For Claude Code, send the prompt /compact

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |

## anima code stop

End the program of a thread and each process below it

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |

## anima code running

List the threads that the runner of this computer started, with their state

## anima code watch

Show the updates of the threads of this computer as they happen

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` | Only the updates of this thread |

## anima code raise-limit

Raise the soft limit of threads one step, after the question of the limit

## anima code accounts

Show the account, the plan and the limits that each agent program of this computer said. They stay on this computer

## anima code pin

Pin a thread of this computer: it is listed first. `--off` takes the pin away

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |
| `--off` | Take the mark away |

## anima code archive

Archive a thread of this computer: it is listed only with the archived threads

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |
| `--off` | Take the mark away |

## anima code rename

Give a thread of this computer a title of your own; with no title, the title of its program again

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |
| `<TITLE>` | The new title. With none, the thread takes the title of its program again |

## anima code remove

Remove a thread from the list of Anima, after a question. The session files of Claude Code or Codex stay on disk; a thread that runs is refused

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |

## anima code settle

Settle a thread of this computer: it goes to the shelf Settled. `--off` takes it back

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |
| `--off` | Take the mark away |

## anima code snooze

Snooze a thread of this computer until a time (`--for 3h` or `--until <RFC 3339>`), at most 30 days. A prompt or a request of its program wakes it before

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |
| `--for <LENGTH>` | How long, as a number and a unit: `90m`, `3h`, `2d` |
| `--until <UNTIL>` | The end of the snooze, as RFC 3339 (`2026-11-23T09:00:00+01:00`) |

## anima code wake

End the snooze of a thread of this computer now

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |

## anima code listings

List the threads of this computer that are pinned, archived, renamed, removed, settled or snoozed

## anima code models

Show the models that each agent program of this computer offers for a start

## anima code projects

List the projects of this computer, or add, rename or remove one. A project is a folder whose threads are listed under its name

## anima code projects create

Create a new folder, initialize Git and add it as a project. The parent must exist

| Argument or flag | Description |
| --- | --- |
| `<FOLDER>` |  |
| `--name <NAME>` |  |

## anima code projects clone

Clone a Git repository over anonymous HTTPS and add it as a project on this computer

| Argument or flag | Description |
| --- | --- |
| `<URL>` | An HTTPS URL without credentials, query parameters or a fragment |
| `<FOLDER>` | A new folder with an existing parent |
| `--name <NAME>` |  |

## anima code projects add

Add a folder of this computer as a project

| Argument or flag | Description |
| --- | --- |
| `<FOLDER>` |  |
| `--name <NAME>` | The name of the project; by default the last part of the folder |

## anima code projects rename

Give a project a new name

| Argument or flag | Description |
| --- | --- |
| `<FOLDER>` |  |
| `<NAME>` |  |

## anima code projects remove

Take a project off the list. No file and no thread of it changes

| Argument or flag | Description |
| --- | --- |
| `<FOLDER>` |  |

## anima code files

List the files and folders of the working folder of a thread that the runner started, the best match for the words first, as the `@` list of the composer. Secrets and the folders of tools and of build output are left out

| Argument or flag | Description |
| --- | --- |
| `<THREAD>` |  |
| `<QUERY>` | Words of a name or a path; with none, the top of the folder Default: ``. |
| `--most <MOST>` | The most paths to show Default: `50`. |

## anima code commands

List the commands and the skills of an agent program, as the / and $ lists of the composer: of a thread that the runner started, or of a program in a folder

| Argument or flag | Description |
| --- | --- |
| `--thread <THREAD>` | A thread that the runner started |
| `--program <PROGRAM>` | A program, with the folder of a new thread Values: `claude-code`, `codex`, `grok`. |
| `--folder <FOLDER>` | An absolute folder, or a relative one from here |

## anima code folders

List the folders in one folder of this computer, to choose a project for a thread. Only names of folders: no file and no link

| Argument or flag | Description |
| --- | --- |
| `<FOLDER>` | An absolute folder, or a relative one from here; with none, the folder here Default: `.`. |
| `--hidden` | Show the hidden folders too (a name that starts with a dot) |

## anima containers

The Docker containers of a device (list, projects, logs, inspect, images, volumes, networks, updates), and the text of a Compose file (check-file, from-run)

## anima containers list

List the containers of a device: name, state, image, ports, Compose project

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima containers logs

Print the last lines of the log of one container (needs a login, not an API key)

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `<CONTAINER>` | The container: its exact name, or 12 to 64 digits of its identifier |
| `-n, --lines <LINES>` | How many of the last lines, 1 to 1000; 200 when not given |
| `-t, --timestamps` | Print the time Docker took each line before it |

## anima containers inspect

Show the details of one container: command, restart policy, health check, mounts, networks, labels, processes, and the names of its environment variables (needs a login, not an API key)

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |
| `<CONTAINER>` | The container: its exact name, or 12 to 64 digits of its identifier |

## anima containers start

Queue a start on one Docker container

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or exact name |
| `<CONTAINER>` | The container's exact name, full ID or unique ID prefix of at least 12 digits |

## anima containers stop

Queue a stop on one Docker container

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or exact name |
| `<CONTAINER>` | The container's exact name, full ID or unique ID prefix of at least 12 digits |

## anima containers restart

Queue a restart on one Docker container

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or exact name |
| `<CONTAINER>` | The container's exact name, full ID or unique ID prefix of at least 12 digits |

## anima containers action-status

Read the state of a queued container action

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The action ID printed when the request was queued |

## anima containers apply

Submit a managed Compose application as the signed-in operator

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | An enrolled device's ID or exact name |
| `<COMPOSE_FILE>` | A Compose file, or `-` for standard input |
| `--env-file <ENV_FILE>` | Optional environment file. Use a path or `-` for standard input |
| `--application <APPLICATION>` | Application ID from a previous apply, to update it |
| `--no-pull` | Reuse the application's recorded image digests |
| `--discard-previous` | Discard the previous version after the apply |

## anima containers apply-status

Show the last state and health of a managed Compose apply

| Argument or flag | Description |
| --- | --- |
| `<ID>` | Apply ID printed when the apply was queued |

## anima containers apply-targets

List devices that currently accept Compose applies

## anima containers remove

Remove an application that Anima installed, as the signed-in operator (needs a login)

| Argument or flag | Description |
| --- | --- |
| `<APPLICATION>` | The application ID that the apply printed |
| `--volumes` | Also delete the named volumes and bind folders of the application. The device refuses it unless its setting "The hub may delete volumes" is on |
| `--images` | Also remove the images pulled for the application that no container uses |

## anima containers remove-status

Show the state of an application removal and what it took away

| Argument or flag | Description |
| --- | --- |
| `<ID>` | Removal ID printed when the removal was queued |

## anima containers prune

Remove the stopped containers, unused networks and unused images of a device, as the signed-in operator (needs a login). Asks first; `--yes` answers for you

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | An enrolled device's ID or exact name |
| `--containers` | Remove the stopped containers of the applications that Anima installed |
| `--images` | Remove the images pulled for an application that no container uses |
| `--networks` | Remove the networks of an application that no container uses |

## anima containers prune-status

Show the state of a clean-up and what it took away

| Argument or flag | Description |
| --- | --- |
| `<ID>` | Clean-up ID printed when the clean-up was queued |

## anima containers images

List the images of a device, with the size of each and the space a clean-up can free

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima containers volumes

List the volumes of a device, with the size of each and the space a clean-up can free

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima containers networks

List the networks of Docker on a device, with the containers on each

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima containers projects

List the Compose projects of a device: state, running count, and where Compose found the project (its folder and files on the device)

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima containers updates

Show for each container whether its public registry has a newer image for its tag. Anima updates nothing

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima containers check-file

Check the syntax of a Compose file (`-` for standard input). No device is reached. It is a check of the syntax only: it does not say that a machine accepts the file. The exit status is 1 when the file has an error

| Argument or flag | Description |
| --- | --- |
| `<FILE>` | The Compose file, or `-` for standard input |

## anima containers from-run

Change one `docker run` command into a Compose file: give the command after `--`, or on standard input. Nothing is run and no device is reached. The file goes to standard output and the notes to standard error

| Argument or flag | Description |
| --- | --- |
| `<COMMAND>...` | The `docker run` command, after `--`. Your shell fills its variables and removes its quotes first. With no command here, it is read from standard input as you wrote it You can give it more than once. |

## anima catalogue

The catalogue of applications that ships with Anima (list, show, install)

## anima catalogue list

List the entries of the catalogue: kind, tier (tested or generated), class (application or shell), version, marks, the day of the last test on a machine and the day of the last pin of the images

## anima catalogue show

Show one entry: its fields, its tier, class, streams and optional parts, the reason why the hub does not install it, the names of its environment variables and its Compose file

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The identifier of the entry, as `anima catalogue list` shows it |

## anima catalogue install

Ask the hub to install one entry on a device. The hub refuses today and says why; the exit status is 1

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The identifier of the entry, as `anima catalogue list` shows it |
| `--device <DEVICE>` | The device's ID or its exact name Required. |
| `--digest <DIGEST>` | The digest of the image (`sha256:...`, as `anima catalogue show` gives it): a generated entry is installed only when the request names it (OD-HOST-50) |

## anima route

Public names of applications, served by the hub (list, show, add, check, remove)

## anima route list

List the public names of an application, or of each

| Argument or flag | Description |
| --- | --- |
| `--application <APPLICATION>` | Only the names of this application (its ID) |

## anima route show

Show one public name with its proof, certificate and counts

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The route's ID (`anima route list`) |

## anima route add

Make an application public under a name (login token only)

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | The DNS name, such as `photos.example.com` |
| `--application <APPLICATION>` | The application's ID Required. |
| `--device <DEVICE>` | The device's ID Required. |
| `--port <PORT>` | The port of the application; not for a redirect. The route serves only when the hub's record of the application names this device and this port |
| `--kind <KIND>` | What the route carries Values: `web`, `redirect`, `tcp-stream`, `udp-stream`. Default: `web`. |
| `--access <ACCESS>` | Who may reach it: only the devices of the network of Anima, or the internet Values: `private`, `public`. Default: `private`. |
| `--listen-port <LISTEN_PORT>` | The port of the hub that a stream listens on (1024 or more, in the range of the hub) |
| `--protocol <PROTOCOL>` | The protocol of a stream, needed when it is public: imaps (993), pop3s (995), smtps (465), ldaps (636), xmpps (5223) over TCP; openvpn (1194), wireguard (51820) over UDP. The usual port is a hint only |
| `--redirect-to <REDIRECT_TO>` | The one `https://` address of a redirect |

## anima route check

Read the proof of a name once (login token only)

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The route's ID (`anima route list`) |

## anima route remove

Remove a public name (login token only)

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The route's ID (`anima route list`) |

## anima check

Checks (list, get, create, update, delete, pause, resume, heartbeats, defaults, notifications)

## anima check list

List the checks of a device, with their kind and key settings

| Argument or flag | Description |
| --- | --- |
| `--device <DEVICE>` | The device whose checks to list, by ID or exact name Required. |

## anima check get

Show one check by ID, or by exact name with --device

| Argument or flag | Description |
| --- | --- |
| `<CHECK>` | The check's ID, or its exact name together with --device |
| `--device <DEVICE>` | The device that holds the check, by ID or exact name; needed when the check is a name |

## anima check create

Create a check from a JSON file with its kind and settings

| Argument or flag | Description |
| --- | --- |
| `--device <DEVICE>` | The device to check, by ID or exact name Required. |
| `--name <NAME>` | The check's name Required. |
| `--from-file <FILE>` | A JSON file with the kind and settings (K1 `CheckConfigInput`), or - for standard input Required. |
| `--parent <PARENT>` | A group check on the same device that holds this one, by ID or exact name |
| `--interval-seconds <INTERVAL_SECONDS>` | Seconds between runs (default 60) |
| `--retries <RETRIES>` | Failed runs in a row before the check is Down (default 3) |
| `--retry-interval-seconds <RETRY_INTERVAL_SECONDS>` | Seconds between retries (default 20) |
| `--degraded-threshold-ms <DEGRADED_THRESHOLD_MS>` | Response time above which the check is Degraded, in milliseconds (default 1000) |
| `--invert` | Count a failure as Up and a success as Down |

## anima check update

Change a check's settings

| Argument or flag | Description |
| --- | --- |
| `<CHECK>` | The check's ID, or its exact name together with --device |
| `--device <DEVICE>` | The device that holds the check, by ID or exact name; needed when the check is a name |
| `--name <NAME>` | A new name |
| `--from-file <FILE>` | Replace the settings with this JSON file (K1 `CheckConfigInput`), or - for standard input |
| `--parent <PARENT>` | Move the check into this group check, by ID or exact name |
| `--no-parent` | Take the check out of its group |
| `--interval-seconds <INTERVAL_SECONDS>` | Seconds between runs |
| `--retries <RETRIES>` | Failed runs in a row before the check is Down |
| `--retry-interval-seconds <RETRY_INTERVAL_SECONDS>` | Seconds between retries |
| `--degraded-threshold-ms <DEGRADED_THRESHOLD_MS>` | Response time above which the check is Degraded, in milliseconds |
| `--invert <INVERT>` | Count a failure as Up and a success as Down: true or false Values: `true`, `false`. |

## anima check delete

Delete a check and its heartbeats

| Argument or flag | Description |
| --- | --- |
| `<CHECK>` | The check's ID, or its exact name together with --device |
| `--device <DEVICE>` | The device that holds the check, by ID or exact name; needed when the check is a name |

## anima check pause

Stop a check's runs

| Argument or flag | Description |
| --- | --- |
| `<CHECK>` | The check's ID, or its exact name together with --device |
| `--device <DEVICE>` | The device that holds the check, by ID or exact name; needed when the check is a name |

## anima check resume

Restart a paused check

| Argument or flag | Description |
| --- | --- |
| `<CHECK>` | The check's ID, or its exact name together with --device |
| `--device <DEVICE>` | The device that holds the check, by ID or exact name; needed when the check is a name |

## anima check heartbeats

Show a page of a check's heartbeats, newest first

| Argument or flag | Description |
| --- | --- |
| `<CHECK>` | The check's ID, or its exact name together with --device |
| `--device <DEVICE>` | The device that holds the check, by ID or exact name; needed when the check is a name |
| `--limit <LIMIT>` | Heartbeats per page, 1 to 500 Default: `100`. |
| `--after <AFTER>` | Start after this cursor (from the previous page) |
| `--all` | Every page, not only the first |

## anima check watch

Print each heartbeat until interrupted

| Argument or flag | Description |
| --- | --- |
| `--check <CHECK>` | Only this check: its ID, or its exact name together with --device |
| `--device <DEVICE>` | Only this device's checks, by ID or exact name |

## anima check defaults

The values a new check starts with

## anima check defaults get

Show the defaults

## anima check defaults set

Change the defaults

| Argument or flag | Description |
| --- | --- |
| `--interval-seconds <INTERVAL_SECONDS>` | Seconds between runs |
| `--retries <RETRIES>` | Failed runs in a row before a check is Down |
| `--retry-interval-seconds <RETRY_INTERVAL_SECONDS>` | Seconds between retries |
| `--degraded-threshold-ms <DEGRADED_THRESHOLD_MS>` | Response time above which a check is Degraded, in milliseconds |

## anima check notifications

Which channels a check tells

## anima check notifications set

Set the channels a check tells and how often it repeats

| Argument or flag | Description |
| --- | --- |
| `<CHECK>` | The check's ID, or its exact name together with --device |
| `--device <DEVICE>` | The device that holds the check, by ID or exact name; needed when the check is a name |
| `--channel <ID>` | A channel ID to tell; repeat for more than one You can give it more than once. |
| `--none` | Tell no channel |
| `--resend-every-beats <RESEND_EVERY_BEATS>` | Send again after each N Down heartbeats, 0 to 1000; 0 never repeats Default: `0`. |

## anima maintenance

Maintenance windows (list, create, update, delete, start, stop)

## anima maintenance list

List the maintenance windows

## anima maintenance create

Create a window

| Argument or flag | Description |
| --- | --- |
| `--name <NAME>` | The window's name |
| `--kind <KIND>` | How the window is scheduled Values: `manual`, `single`, `recurring-interval`, `recurring-weekday`, `recurring-day-of-month`. |
| `--timezone <TIMEZONE>` | The time zone the times are local to, such as Europe/Berlin |
| `--starts-at <STARTS_AT>` | `SINGLE`: when it starts (RFC 3339) |
| `--ends-at <ENDS_AT>` | `SINGLE`: when it ends (RFC 3339) |
| `--first-start-at <FIRST_START_AT>` | `RECURRING_INTERVAL`: the first start (RFC 3339) |
| `--every-days <EVERY_DAYS>` | `RECURRING_INTERVAL`: days between starts |
| `--weekdays <WEEKDAYS>` | `RECURRING_WEEKDAY`: weekdays, such as mon,wed (or repeat the flag) Values: `mon`, `tue`, `wed`, `thu`, `fri`, `sat`, `sun`. You can give it more than once. |
| `--days-of-month <DAYS_OF_MONTH>` | `RECURRING_DAY_OF_MONTH`: 1 to 31, or -1 for the last day, such as 1,15 (or repeat the flag) You can give it more than once. |
| `--start-time <START_TIME>` | `RECURRING_WEEKDAY` and `RECURRING_DAY_OF_MONTH`: the local start, HH:MM |
| `--duration-minutes <DURATION_MINUTES>` | How long a recurring window lasts, in minutes |
| `--targets <TYPE:TARGET>` | What the window covers: device:ID-or-name, check:ID or check:DEVICE/NAME, tag:NAME, comma separated (or repeat the flag) You can give it more than once. |

## anima maintenance update

Change a window; flags you leave out keep their value

| Argument or flag | Description |
| --- | --- |
| `<WINDOW>` | The window's ID or exact name |
| `--name <NAME>` | The window's name |
| `--kind <KIND>` | How the window is scheduled Values: `manual`, `single`, `recurring-interval`, `recurring-weekday`, `recurring-day-of-month`. |
| `--timezone <TIMEZONE>` | The time zone the times are local to, such as Europe/Berlin |
| `--starts-at <STARTS_AT>` | `SINGLE`: when it starts (RFC 3339) |
| `--ends-at <ENDS_AT>` | `SINGLE`: when it ends (RFC 3339) |
| `--first-start-at <FIRST_START_AT>` | `RECURRING_INTERVAL`: the first start (RFC 3339) |
| `--every-days <EVERY_DAYS>` | `RECURRING_INTERVAL`: days between starts |
| `--weekdays <WEEKDAYS>` | `RECURRING_WEEKDAY`: weekdays, such as mon,wed (or repeat the flag) Values: `mon`, `tue`, `wed`, `thu`, `fri`, `sat`, `sun`. You can give it more than once. |
| `--days-of-month <DAYS_OF_MONTH>` | `RECURRING_DAY_OF_MONTH`: 1 to 31, or -1 for the last day, such as 1,15 (or repeat the flag) You can give it more than once. |
| `--start-time <START_TIME>` | `RECURRING_WEEKDAY` and `RECURRING_DAY_OF_MONTH`: the local start, HH:MM |
| `--duration-minutes <DURATION_MINUTES>` | How long a recurring window lasts, in minutes |
| `--targets <TYPE:TARGET>` | What the window covers: device:ID-or-name, check:ID or check:DEVICE/NAME, tag:NAME, comma separated (or repeat the flag) You can give it more than once. |

## anima maintenance delete

Delete a window

| Argument or flag | Description |
| --- | --- |
| `<WINDOW>` | The window's ID or exact name |

## anima maintenance start

Turn a manual window on

| Argument or flag | Description |
| --- | --- |
| `<WINDOW>` | The manual window's ID or exact name |

## anima maintenance stop

Turn a manual window off

| Argument or flag | Description |
| --- | --- |
| `<WINDOW>` | The manual window's ID or exact name |

## anima link

Devices of the hub's link (devices, invite, revoke)

## anima link enable-ssh

Set up private SSH access on this computer (asks for native administrator approval)

| Argument or flag | Description |
| --- | --- |
| `--state <STATE>` | Advanced: the enrolled anima-link state folder |
| `--link-program <LINK_PROGRAM>` | Advanced: the installed anima-link executable |

## anima link devices

Show the devices the link permits: name, fingerprint, path, expiry and open streams

## anima link relay

Show the relay of the hub's link: its nodes, whether it is the hub's own or shared, and a move that waits

## anima link invite

Make a single-use invite for a new device (a login token is needed)

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | Optional override for the device's own name (up to 64 visible characters) Default: ``. |
| `--to-file <PATH>` | Write the secret to this file (mode 0600) instead of standard output |
| `--force` | Replace the --to-file file when it already exists |

## anima link install

Make the install code of a computer with no application, for the install script: it joins the link and enrols the daemon (a login token is needed)

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | The computer's name, 1 to 64 visible characters |
| `--to-file <PATH>` | Write the secret to this file (mode 0600) instead of standard output |
| `--force` | Replace the --to-file file when it already exists |

## anima link revoke

Remove a device from the link by its key and close its streams (a login token is needed)

| Argument or flag | Description |
| --- | --- |
| `<KEY>` | The device's key, as `anima link devices` shows it |

## anima session

Remote sessions (list, end)

## anima session list

List sessions, newest first, with pages

| Argument or flag | Description |
| --- | --- |
| `--device <DEVICE>` | Only sessions on this device, by ID or exact name |
| `--live` | Only sessions that have not ended |
| `--limit <LIMIT>` | Sessions per page, 1 to 200 Default: `50`. |
| `--after <AFTER>` | Start after this cursor (from the previous page) |
| `--all` | Every page, not only the first |

## anima session end

End a live session

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The session's ID (from `anima session list`) |

## anima session watch

Print each start and end of a session until interrupted

## anima ssh

A terminal on a device through the hub (login token only)

| Argument or flag | Description |
| --- | --- |
| `<DEVICE>` | The device's ID or its exact name |

## anima files

Files on a device through the hub (ls, get, put; login token only)

## anima files ls

List a folder on a device: `anima files ls web-1:/var/log`

| Argument or flag | Description |
| --- | --- |
| `<REMOTE>` | The folder, as `<device>:<path>` (the device by ID or exact name) |

## anima files get

Download a file: `anima files get web-1:/etc/hosts [local]`

| Argument or flag | Description |
| --- | --- |
| `<REMOTE>` | The file, as `<device>:<path>` (the device by ID or exact name) |
| `<LOCAL>` | Where to save it: a file, or a folder to save it in. The current folder by default |
| `--force` | Replace the local file when it exists |

## anima files put

Upload a file; never replaces one: `anima files put ./a.txt web-1:/tmp/`

| Argument or flag | Description |
| --- | --- |
| `<LOCAL>` | The local file |
| `<REMOTE>` | Where on the device, as `<device>:<path>`; a path ending in `/` keeps the local name |

## anima event

Events (list, watch)

## anima event list

List events, newest first, with filters and pages

| Argument or flag | Description |
| --- | --- |
| `--severity <SEVERITY>` | Only events with this severity; repeat for more than one Values: `info`, `warning`, `error`. You can give it more than once. |
| `--source <SOURCE>` | Only events from this source; repeat for more than one Values: `check`, `session`, `device`, `access`, `hub`, `metrics`, `notification`, `vpn`. You can give it more than once. |
| `--device <DEVICE>` | Only events about this device, by name or ID |
| `--since <SINCE>` | Only events at or after this time (RFC 3339, such as 2026-11-01T00:00:00Z) |
| `--search <TEXT>` | Only events whose message or device name holds this text, with case ignored (LOG-011) |
| `--limit <LIMIT>` | Events per page, 1 to 200 Default: `100`. |
| `--after <AFTER>` | Start after this cursor (from the previous page) |
| `--all` | Every page, not only the first |

## anima event watch

Print each new event until interrupted

| Argument or flag | Description |
| --- | --- |
| `--min-severity <MIN_SEVERITY>` | Only events at or above this severity (the hub's default is info) Values: `info`, `warning`, `error`. |

## anima audit

The audit trail (list)

## anima audit list

List the audit trail, newest first

| Argument or flag | Description |
| --- | --- |
| `--actor <ACTOR>` | Only the entries of this actor: a person (user), an AI agent (agent) or the hub itself Values: `user`, `agent`, `hub`. |
| `--limit <LIMIT>` | Entries per page, 1 to 200 Default: `100`. |
| `--after <AFTER>` | Start after this cursor (from the previous page) |
| `--all` | Every page, not only the first |

## anima audit verify

Check that no audit entry was changed or removed (the hash chain)

## anima notify

Notification channels, settings and deliveries

## anima notify channel

Channels: list, create, update, delete and test

## anima notify channel list

List channels. Secrets are never shown: only whether one is stored

## anima notify channel create

Make a channel from a JSON document

| Argument or flag | Description |
| --- | --- |
| `--from-file <FILE>` | The channel as JSON in a file, or - for standard input Required. |

## anima notify channel update

Replace a channel's settings from a JSON document

| Argument or flag | Description |
| --- | --- |
| `<CHANNEL>` | The channel's ID or its exact name |
| `--from-file <FILE>` | The channel as JSON in a file, or - for standard input Required. |

## anima notify channel delete

Delete a channel by ID or exact name

| Argument or flag | Description |
| --- | --- |
| `<CHANNEL>` | The channel's ID or its exact name |

## anima notify channel test

Send a test message through a channel and show the result

| Argument or flag | Description |
| --- | --- |
| `<CHANNEL>` | The channel's ID or its exact name |

## anima notify channel topic

Print a new random topic of 22 characters for an ntfy channel. Nothing is stored

## anima notify settings

The certificate warning days and the message template (get, set)

## anima notify settings get

Show the warning days, the template and the placeholders it may use

## anima notify settings set

Change the warning days or the template; what you leave out stays as it is

| Argument or flag | Description |
| --- | --- |
| `--certificate-days <CERTIFICATE_DAYS>` | Days before expiry, 1 to 365, at most 5, such as 21,14,7 You can give it more than once. |
| `--template-title <TEMPLATE_TITLE>` | The template's title, with placeholders such as {device} |
| `--template-body <TEMPLATE_BODY>` | The template's body, with placeholders |

## anima notify deliveries

What the hub sent, newest first, and whether it arrived

| Argument or flag | Description |
| --- | --- |
| `--channel <CHANNEL>` | Only deliveries through this channel, by name or ID |
| `--limit <LIMIT>` | Deliveries per page, 1 to 200 Default: `50`. |
| `--after <AFTER>` | Start after this cursor (from the previous page) |
| `--all` | Every page, not only the first |

## anima retention

How long the hub keeps records (list, set)

## anima retention list

Show each kind of record, its days and the allowed range

## anima retention set

Set the days the hub keeps one kind of record (a login token is needed)

| Argument or flag | Description |
| --- | --- |
| `<SUBJECT>` | The kind of record Values: `heartbeats`, `metrics`, `events`, `deliveries`. |
| `<DAYS>` | How many days to keep it; the hub names the allowed range when it is outside |

## anima key

API keys (list, create, revoke)

## anima key list

List API keys: name, scope, prefix and expiry. Never the secret

## anima key create

Make an API key and print its secret, once

| Argument or flag | Description |
| --- | --- |
| `--name <NAME>` | A name for the key, 1 to 64 characters and unique Required. |
| `--scope <SCOPE>` | What the key may do: read, or read and change Values: `read`, `write`. Default: `read`. |
| `--for <MADE_FOR>` | Who uses the key: a script you run (user) or an AI agent (agent). The hub records each change made with an agent key as the work of an AI agent. It cannot change later Values: `user`, `agent`. Required. |
| `--permission <PERMISSIONS>` | Allow a write key to set device policy or hold a test device lease. Repeat the flag for more than one. Grant device-lease from a login or browser session Values: `device-policy`, `device-lease`. You can give it more than once. |
| `--expires <EXPIRES>` | When the key stops working: a number of days (90d) or a time (2027-01-31T00:00:00Z), at most a year from now Required. |

## anima key revoke

Revoke an API key by ID or exact name

| Argument or flag | Description |
| --- | --- |
| `<KEY>` | The key's ID or its exact name |

## anima secret

Operational keys of your servers (list, show, add, set, rotate, revoke, remove, grant, ungrant). A value goes in and never comes out

## anima secret list

List the operational keys: provider, due state, active version and consumers. Never a value

## anima secret show

Show one key with its versions and its consumers. Never a value

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | The name of the key |

## anima secret add

Make a key with its first value, which comes from a prompt with no echo, standard input or --from-file

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | The name: 1 to 80 of a-z, 0-9, _, . and -, starting with a letter |
| `--provider <PROVIDER>` | Who issued the key, such as cloudflare Required. |
| `--purpose <PURPOSE>` | What the key is for Required. |
| `--instructions <INSTRUCTIONS>` | How to rotate the key at its provider Default: ``. |
| `--provider-link <URL>` | An https address at the provider |
| `--rotation-days <DAYS>` | The key is due for a rotation this many days after the last one |
| `--expires-at <TIME>` | When the key stops working at its provider (RFC 3339) |
| `--from-file <PATH>` | Read the value from this file (mode 0600, yours), or from standard input for `-`. Without it, a terminal asks with no echo and a pipe is read. The value is never an argument |

## anima secret set

Change the metadata of a key: only what you give changes

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | The name of the key |
| `--provider <PROVIDER>` |  |
| `--purpose <PURPOSE>` |  |
| `--instructions <INSTRUCTIONS>` |  |
| `--provider-link <URL>` | An https address at the provider |
| `--no-provider-link` | Remove the provider link |
| `--rotation-days <DAYS>` |  |
| `--no-rotation-days` | The key is never due for a rotation |
| `--expires-at <TIME>` | When the key stops working at its provider (RFC 3339) |
| `--no-expiry` | The key has no expiry |

## anima secret rotate

Record a new value as the active version; the old version ends at once

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | The name of the key |
| `--rotated-at-provider` | Say that the key was also changed at its provider. Without it the new value is recorded only: the hub changes nothing at the provider |
| `--from-file <PATH>` | Read the value from this file (mode 0600, yours), or from standard input for `-`. Without it, a terminal asks with no echo and a pipe is read |

## anima secret revoke

End the active version with no new one

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | The name of the key |

## anima secret remove

End the key and its retrieval; the name stays taken

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | The name of the key |

## anima secret grant

Let the daemon of a server fetch the key for one workload

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | The name of the key |
| `--device <ID>` | The ID of the device whose daemon fetches the key Required. |
| `--workload <WORKLOAD>` | The workload on that server that uses the key: 1 to 40 of a-z, 0-9, _, . and - Required. |

## anima secret ungrant

End a grant; the daemon drops the key at its next report

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | The name of the key |
| `--device <ID>` | The ID of the device whose daemon fetches the key Required. |
| `--workload <WORKLOAD>` | The workload on that server that uses the key: 1 to 40 of a-z, 0-9, _, . and - Required. |

## anima release

Releases of the desktop application (list, next-version, publishing, create, cancel, log)

## anima release list

List releases, newest first, with their jobs

| Argument or flag | Description |
| --- | --- |
| `--limit <LIMIT>` | Releases per page, 1 to 100 Default: `20`. |
| `--after <AFTER>` | Start after this cursor (from the previous page) |
| `--all` | Every page, not only the first |

## anima release next-version

Show the version the next release should have

## anima release publishing

Show whether this hub can publish a release; `create` is refused when it cannot

## anima release create

Start a release: one build job for each target

| Argument or flag | Description |
| --- | --- |
| `--commit <COMMIT>` | The Git commit to build, 40 lower-case hex digits Required. |
| `--target <TARGET>` | What to build for; repeat for more than one Values: `linux-x86-64`, `darwin-universal`, `windows-x86-64`. You can give it more than once. Required. |

## anima release cancel

Cancel a build job that has not finished

| Argument or flag | Description |
| --- | --- |
| `<JOB>` | The build job's ID (from `anima release list --json`) |

## anima release log

Print the log of a build job

| Argument or flag | Description |
| --- | --- |
| `<JOB>` | The build job's ID |
| `--limit <LIMIT>` | Lines per page, 1 to 1000 Default: `500`. |
| `--after <AFTER>` | Start after this line sequence (from the previous page) |
| `--all` | Every line, following the pages to the end |
| `--follow` | Print the lines that arrive from now on, until the job is published, failed or cancelled. Earlier lines: run without --follow first |

## anima builder

Release builders (list, enrol, revoke)

## anima builder list

List builders and whether each is online

## anima builder enrol

Enrol this computer's address as a builder; prints its token one time

| Argument or flag | Description |
| --- | --- |
| `--name <NAME>` | The builder's name Required. |
| `--os <OS>` | The operating system the builder runs Values: `linux`, `macos`. Required. |
| `--arch <ARCH>` | The processor architecture Values: `x86-64`, `aarch64`. Required. |
| `--to-file <PATH>` | Write the secret to this file (mode 0600) instead of standard output |
| `--force` | Replace the --to-file file when it already exists |

## anima builder revoke

Delete a builder, by ID or exact name, and revoke its token

| Argument or flag | Description |
| --- | --- |
| `<BUILDER>` | The builder's ID or its exact name |

## anima extension

Extensions of the hub (list, on, off)

## anima extension list

List the extensions: key, whether each is on, what it needs and what needs it

## anima extension on

Turn an extension on; asks first when that also turns others on

| Argument or flag | Description |
| --- | --- |
| `<KEY>` | The extension's key, such as projects |

## anima extension off

Turn an extension off; the hub refuses while another extension that is on needs it

| Argument or flag | Description |
| --- | --- |
| `<KEY>` | The extension's key, such as projects |

## anima source

Sources and their accounts (kinds, list, get, connect, sync, pause, resume, remove, watch)

## anima source kinds

List the kinds of source the hub knows: scopes, what each gives and who uses it

## anima source list

List the source accounts with their health and last run

| Argument or flag | Description |
| --- | --- |
| `--source <SOURCE>` | Only the accounts of this source, such as github |

## anima source get

Show one account with its recent runs and their counts

| Argument or flag | Description |
| --- | --- |
| `<ACCOUNT>` | The account's ID or its exact label |

## anima source connect

Connect an account (a login token is needed)

## anima source connect github

Connect a GitHub account: the hub makes the App and you press Create and Install on GitHub, or give an App's private key with `--from-file`

| Argument or flag | Description |
| --- | --- |
| `--label <LABEL>` | A name for the account. Without it, the login of the App's owner |
| `--organisation <LOGIN>` | Make the App in this GitHub organisation, not in your own account |
| `--no-browser` | Print the link and do not open it in a browser |
| `--state` | Show the connection in progress, or that none is |
| `--cancel` | Cancel the connection in progress |
| `--app-id <APP_ID>` | The GitHub App's ID (digits). With `--from-file` |
| `--installation-id <INSTALLATION_ID>` | The installation's ID (digits). With `--from-file` |
| `--from-file <PATH>` | Read the App's private key (PEM) from this file, or from standard input for `-`. The file must be mode 0600 and yours. The key is never taken as an argument. It needs `--label`, `--app-id` and `--installation-id` |

## anima source connect dawarich

Connect a Dawarich server with an API key of its account: the hub then pulls its location points

| Argument or flag | Description |
| --- | --- |
| `--label <LABEL>` | A name for the account Required. |
| `--url <ADDRESS>` | The address of the Dawarich server: `https` (or `http` for a server whose every address is private or on the VPN), the host, the port, and no path Required. |
| `--from-file <PATH>` | Read the API key from this file, or from standard input for `-`. The file must be mode 0600 and yours. Without it the command asks for the key. The key is never an argument |

## anima source sync

Start a sync of an account now

| Argument or flag | Description |
| --- | --- |
| `<ACCOUNT>` | The account's ID or its exact label |

## anima source pause

Pause the syncs of an account

| Argument or flag | Description |
| --- | --- |
| `<ACCOUNT>` | The account's ID or its exact label |

## anima source resume

Resume the syncs of a paused account

| Argument or flag | Description |
| --- | --- |
| `<ACCOUNT>` | The account's ID or its exact label |

## anima source remove

Remove an account and its stored key; keeps or deletes what it imported (a login token is needed)

| Argument or flag | Description |
| --- | --- |
| `<ACCOUNT>` | The account's ID or its exact label |
| `--keep-records` | Keep what the account imported |
| `--delete-records` | Delete what the account imported |

## anima source watch

Print each change of an account (or of all) until interrupted

| Argument or flag | Description |
| --- | --- |
| `<ACCOUNT>` | Only this account, by ID or exact label; without it, every account |

## anima project

Projects found in repositories (list, get, leave-out, restore, resource)

## anima project list

List the projects, or with `--left-out` the ones with repositories you left out

| Argument or flag | Description |
| --- | --- |
| `--left-out` | Only the projects whose repositories are all left out |
| `--limit <LIMIT>` | Projects per page, 1 to 200 Default: `50`. |
| `--after <AFTER>` | Start after this cursor (from the previous page) |
| `--all` | Every page, not only the first |
| `--order <ORDER>` | Order of projects across all pages Values: `name`, `last-commit`, `created`, `commit-count`, `stars`. |
| `--language <LANGUAGE>` | GitHub's primary language |
| `--min-size-kib <MIN_SIZE_KIB>` | Minimum repository size in KiB |
| `--max-size-kib <MAX_SIZE_KIB>` | Maximum repository size in KiB |
| `--group <GROUP>` | Only the projects of this group: its name or ID (`anima project group list`) |
| `--ungrouped` | Only the projects in no group |

## anima project get

Show one project: repositories and resources

| Argument or flag | Description |
| --- | --- |
| `<SLUG>` | The project's slug |

## anima project leave-out

Leave a repository out: the hub does not read it again until you restore it

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository's full name (owner/name) or its ID |

## anima project restore

Restore a repository that was left out

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository's full name (owner/name) or its ID |

## anima project resource

A resource found in a project's repositories

## anima project resource confirm

Confirm the resources of one kind that the hub found in a project

| Argument or flag | Description |
| --- | --- |
| `<SLUG>` | The project's slug |
| `<KIND>` | The kind of resource Values: `cloudflare`, `vercel`, `server`, `desktop-application`. |

## anima project build

Queue or inspect a source image build

## anima project build queue

Queue a project's exact commit

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | A repository ID from `anima project get --json` |
| `<COMMIT>` | The full 40-digit Git commit |
| `--target <TARGET>` | Values: `linux-x86_64`, `linux-aarch64`. Required. |
| `--strategy <STRATEGY>` | Values: `auto`, `dockerfile`, `railpack`. Default: `auto`. |
| `--memory-mib <MEMORY_MIB>` | Build memory, from 512 to 2048 MiB. The hub defaults to 2048 |

## anima project build status

Read a previously queued source build

| Argument or flag | Description |
| --- | --- |
| `<ID>` |  |

## anima project build placement

Show the project's build pin and candidate node IDs

| Argument or flag | Description |
| --- | --- |
| `<PROJECT>` |  |

## anima project build pin

Pin the project's builds to an enrolled node

| Argument or flag | Description |
| --- | --- |
| `<PROJECT>` |  |
| `<DEVICE>` |  |

## anima project build unpin

Clear the project's build node

| Argument or flag | Description |
| --- | --- |
| `<PROJECT>` |  |

## anima project build download

Save the verified OCI archive of one completed attempt

| Argument or flag | Description |
| --- | --- |
| `<JOB>` | The source build ID |
| `<ATTEMPT>` | The successful attempt number returned by build status |
| `--output <OUTPUT>` | A new local file to receive the archive Required. |

## anima project build inspect-image

Verify and show the exact runnable image of a completed build attempt

| Argument or flag | Description |
| --- | --- |
| `<JOB>` | The source build ID |
| `<ATTEMPT>` | The successful attempt number returned by build status |

## anima project build publish-image

Copy a confirmed image by digest to the hub's configured private registry

| Argument or flag | Description |
| --- | --- |
| `<JOB>` | The source build ID |
| `<ATTEMPT>` | The successful attempt number returned by build status |
| `--receipt <RECEIPT>` | The receipt shown by inspect-image Required. |
| `--digest <DIGEST>` | The SHA-256 image digest shown by inspect-image Required. |

## anima project group

Your own groups of projects (PRO-059)

## anima project group list

List the groups, with the number of projects in each

## anima project group create

Make a group, with the projects that you name in it

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | 1 to 60 characters |
| `<PROJECTS>...` | The slugs of the projects to put in it; a project in a different group moves You can give it more than once. |

## anima project group import

Import a device group, including an empty one, without replacing shared assignments

| Argument or flag | Description |
| --- | --- |
| `<SOURCE>` | Stable UUID of the device group; reuse on every retry |
| `<NAME>` | The device group's name |
| `<PROJECTS>...` | Project IDs (not slugs); unknown IDs stay unacknowledged You can give it more than once. |

## anima project group rename

Give a group a different name

| Argument or flag | Description |
| --- | --- |
| `<GROUP>` | The group's name or ID |
| `<NAME>` | The new name |

## anima project group delete

Delete a group. Its projects stay, with no group; none is left out

| Argument or flag | Description |
| --- | --- |
| `<GROUP>` | The group's name or ID |

## anima project group add

Put projects in a group; a project in a different group moves

| Argument or flag | Description |
| --- | --- |
| `<GROUP>` | The group's name or ID |
| `<PROJECTS>...` | The slugs of the projects You can give it more than once. |

## anima project group remove

Take projects out of their group

| Argument or flag | Description |
| --- | --- |
| `<PROJECTS>...` | The slugs of the projects You can give it more than once. |

## anima pr

Pull requests of a repository (list, get, merge)

## anima pr list

List the pull requests of a repository, newest updated first

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `--state <STATE>` | Which pull requests to list Values: `open`, `closed`, `all`. Default: `open`. |
| `--checks` | Also ask GitHub whether each can merge and how its checks stand (costs requests) |
| `--limit <LIMIT>` | Pull requests per page, 1 to 50 Default: `20`. |
| `--after <AFTER>` | Start after this cursor (from the previous page) |
| `--all` | Every page, not only the first |
| `--fresh` | Skip the hub's cache and ask GitHub again |

## anima pr get

Show one pull request: fields, checks, whether it can merge, and with `--comments` its comments

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `<NUMBER>` | The pull request's number |
| `--comments` | Also show the comments, oldest first |
| `--comment-limit <COMMENT_LIMIT>` | Comments to show with `--comments`, 1 to 100 Default: `30`. |
| `--all-comments` | Every comment, not only the first page |
| `--fresh` | Skip the hub's cache and ask GitHub again |

## anima pr merge

Merge one pull request, or up to 20 one after another. Needs the operator's sign-in

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `<NUMBERS>...` | The pull request's number; give up to 20 to merge them one after another You can give it more than once. |
| `--method <METHOD>` | How to merge; the repository must allow it Values: `merge`, `squash`, `rebase`. Required. |
| `--sha <SHA>` | The 40-digit head commit you looked at. Required for one number whenever no question is asked: with `--yes`, `--no-input` or no terminal |
| `--allow-failing-checks` | Also merge when a check that is not required failed. One number only |
| `--fork <OWNER/NAME>` | For a pull request from a fork: its head repository, typed exactly. One number only; `--yes` does not stand for it |

## anima issue

Issues of a repository (list, get, create, comment, close, reopen)

## anima issue list

List the issues of a repository, newest updated first (pull requests are not in it)

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `--state <STATE>` | Which issues to list Values: `open`, `closed`, `all`. Default: `open`. |
| `--limit <LIMIT>` | Issues per page, 1 to 100 Default: `30`. |
| `--after <AFTER>` | Start after this cursor (from the previous page) |
| `--all` | Every page, not only the first |
| `--fresh` | Skip the hub's cache and ask GitHub again |

## anima issue get

Show one issue: fields and body, and with `--comments` its comments

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `<NUMBER>` | The issue's number |
| `--comments` | Also show the comments, oldest first |
| `--comment-limit <COMMENT_LIMIT>` | Comments to show with `--comments`, 1 to 100 Default: `30`. |
| `--all-comments` | Every comment, not only the first page |
| `--fresh` | Skip the hub's cache and ask GitHub again |

## anima issue create

Make an issue on GitHub

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `--title <TITLE>` | The title, 1 to 256 characters Required. |
| `--body-file <PATH|->` | The body in Markdown, from a file or `-` for standard input |
| `--label <NAME>` | A label to set; repeat for more (at most 20) You can give it more than once. |

## anima issue comment

Add a comment to an issue or a pull request

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `<NUMBER>` | The number of the issue or the pull request |
| `--body-file <PATH|->` | The comment in Markdown, from a file or `-` for standard input Required. |

## anima issue close

Close an issue

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `<NUMBER>` | The issue's number |
| `--reason <REASON>` | Why it is closed Values: `completed`, `not-planned`. |

## anima issue reopen

Open a closed issue again

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `<NUMBER>` | The issue's number |

## anima workflow

Workflows of a repository and their runs (list, start, runs, run, rerun, cancel)

## anima workflow list

List the workflows of a repository, by name

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `--fresh` | Skip the hub's cache and ask GitHub again |

## anima workflow start

Start a workflow by hand on a branch. Needs the operator's sign-in

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `<WORKFLOW>` | The workflow's ID or its path, such as `.github/workflows/release.yml` |
| `--branch <BRANCH>` | The branch to run it on Required. |
| `--input <NAME=VALUE>` | A named input of the workflow, `name=value`; repeat for more (at most 25) You can give it more than once. |

## anima workflow runs

List the runs of a repository, newest first

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `--branch <BRANCH>` | Only runs on this branch |
| `--status <STATUS>` | Only runs with this status Values: `queued`, `in-progress`, `completed`. |
| `--jobs` | Also count each run's jobs (costs a request for each run) |
| `--limit <LIMIT>` | Runs per page, 1 to 50 Default: `20`. |
| `--after <AFTER>` | Start after this cursor (from the previous page) |
| `--all` | Every page, not only the first |
| `--fresh` | Skip the hub's cache and ask GitHub again |

## anima workflow run

Show one run with its jobs

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `<RUN>` | The run's ID, as `anima workflow runs` shows it |
| `--fresh` | Skip the hub's cache and ask GitHub again |

## anima workflow rerun

Run a finished run again, or with `--failed` only its failed jobs. Needs the operator's sign-in

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `<RUN>` | The run's ID, as `anima workflow runs` shows it |
| `--failed` | Run only the failed jobs again |

## anima workflow cancel

Cancel a queued or running run. Needs the operator's sign-in

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `<RUN>` | The run's ID, as `anima workflow runs` shows it |

## anima forge

Browse the files of a repository through the hub

## anima forge code

List or read repository files

## anima forge code ls

List one directory of a repository: kind, size, name

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `<PATH>` | The directory from the repository root; default the root |
| `--ref <REFERENCE>` | A branch name or a 40-digit commit; default the repository's default branch |
| `--fresh` | Skip the hub's cache and ask GitHub again |

## anima forge code show

Print a text file exactly as it is (needs a login, not an API key)

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `<PATH>` | The file from the repository root, as it is (spaces and non-ASCII letters included) |
| `--ref <REFERENCE>` | A branch name or a 40-digit commit; default the repository's default branch |

## anima repo

The history of a repository on GitHub (commits, branches, releases, status set)

## anima repo commits

List the commits of a branch or a commit, newest first

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `--ref <REFERENCE>` | A branch name or a 40-digit commit to read from; default the repository's default branch |
| `--checks` | Also count each commit's checks (costs two GitHub requests for each commit) |
| `--limit <LIMIT>` | Commits per page, 1 to 100 Default: `30`. |
| `--after <AFTER>` | Start after this cursor (from the previous page) |
| `--all` | Every page, not only the first |
| `--fresh` | Skip the hub's cache and ask GitHub again |

## anima repo branches

List the branches of a repository, by name

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `--limit <LIMIT>` | Branches per page, 1 to 100 Default: `100`. |
| `--after <AFTER>` | Start after this cursor (from the previous page) |
| `--all` | Every page, not only the first |
| `--fresh` | Skip the hub's cache and ask GitHub again |

## anima repo releases

List the releases on GitHub of a repository, newest first

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `--limit <LIMIT>` | Releases per page, 1 to 100 Default: `20`. |
| `--after <AFTER>` | Start after this cursor (from the previous page) |
| `--all` | Every page, not only the first |
| `--fresh` | Skip the hub's cache and ask GitHub again |

## anima repo status

Commit statuses under an `anima/` context (set)

## anima repo status set

Write a commit status under an `anima/` context. Needs the operator's sign-in

| Argument or flag | Description |
| --- | --- |
| `<REPOSITORY>` | The repository: `owner/name` or its ID |
| `<SHA>` | The commit, 40 hex digits |
| `--state <STATE>` | The status Values: `pending`, `success`, `failure`, `error`. Required. |
| `--context <CONTEXT>` | `anima/` and then 1 to 40 of a-z, 0-9 and -, such as `anima/build` Required. |
| `--description <DESCRIPTION>` | At most 140 characters; the hub cuts a longer one |
| `--url <URL>` | A link below the hub's public address |

## anima vpn

The VPN (status, invite, router-key, register, renew, approve-route)

## anima vpn status

Show the hub, each site's path and every node, with key expiry

| Argument or flag | Description |
| --- | --- |
| `--watch` | Print a line for each new picture until interrupted, instead of the picture now |

## anima vpn invite

Make a one-hour, single-use key for a Linux computer of yours

| Argument or flag | Description |
| --- | --- |
| `--to-file <PATH>` | Write the secret to this file (mode 0600) instead of standard output |
| `--force` | Replace the --to-file file when it already exists |

## anima vpn router-key

Make a one-hour, single-use key for the subnet router of a site

| Argument or flag | Description |
| --- | --- |
| `--site <SITE>` | The site the subnet router serves, by name or ID Required. |
| `--to-file <PATH>` | Write the secret to this file (mode 0600) instead of standard output |
| `--force` | Replace the --to-file file when it already exists |

## anima vpn register

Register the computer that shows this auth ID

| Argument or flag | Description |
| --- | --- |
| `<AUTH_ID>` | The auth ID the new computer shows on its own screen |

## anima vpn renew

Give an untagged operator node a new key expiry

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | The node's name, as `anima vpn status` shows it |

## anima vpn approve-route

Approve the waiting route of a site's router

| Argument or flag | Description |
| --- | --- |
| `--site <SITE>` | The site, by name or ID Required. |

## anima timeline

What happened, from the records of every domain (list)

## anima timeline list

List what happened in a span of time, newest first

| Argument or flag | Description |
| --- | --- |
| `--from <FROM>` | Start of the span (RFC 3339, such as 2026-11-01T00:00:00Z); one day before --to when not given |
| `--to <TO>` | End of the span, not included (RFC 3339); now when not given |
| `--category <CATEGORY>` | Only entries of this category; repeat for more than one Values: `sleep`, `workout`, `visit`, `travel`, `code`, `message`, `post`, `media`, `reading`, `spending`, `document`, `device`, `session`, `note`. You can give it more than once. |
| `--limit <LIMIT>` | Entries per page, 1 to 200 Default: `100`. |
| `--after <AFTER>` | Start after this cursor (from the previous page) |
| `--all` | Every page, not only the first |

## anima record-link

Links between records of different extensions (list, add, remove)

## anima record-link list

List the links that start or end at a record

| Argument or flag | Description |
| --- | --- |
| `<RECORD>` | The record, as kind:id, such as person:1234 or date:2026-11-16 |

## anima record-link add

Link one record to another

| Argument or flag | Description |
| --- | --- |
| `<SOURCE>` | The record the link starts at, as kind:id |
| `<TARGET>` | The record the link points to, as kind:id. It does not have to exist |
| `--kind <KIND>` | What the link means, in lower snake case, such as `lent_to` Required. |
| `--label <LABEL>` | The text to show for the target while it has no record, such as a person's name |

## anima record-link remove

Remove a link; the two records stay

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The link's ID (see `anima record-link list`) |

## anima file

The files of records and the archives of imports (list, upload, download, remove, archive)

## anima file list

List the files of a record

| Argument or flag | Description |
| --- | --- |
| `<OWNER>` | The record, as kind:id, such as book:1234 |

## anima file upload

Send a file of this computer to the hub, sealed there

| Argument or flag | Description |
| --- | --- |
| `<PATH>` | The file of this computer to send |
| `--owner <OWNER>` | The record the file belongs to, as kind:id Required. |
| `--name <NAME>` | The name to keep; the name of the file when not given |
| `--key <KEY>` | The data key that seals it: `engine` or the key of the extension that owns the record Default: `engine`. |
| `--archive <ARCHIVE>` | The archive of the import it belongs to (see `anima file archive add`) |
| `--keep-location` | Keep the GPS position of a photo as a field of the file (FIL-003). Without it the hub keeps no position |
| `--type <MEDIA_TYPE>` | The media type; from the name of the file when not given |

## anima file download

Write the bytes of a file to a new file of this computer

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The file's ID (see `anima file list`) |
| `-o, --output <OUTPUT>` | The new file of this computer to write. A file that exists is not replaced Required. |

## anima file remove

Remove a file; its stored piece goes when no other file has the same bytes

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The file's ID (see `anima file list`) |

## anima file archive

The archives of imports (add, remove)

## anima file archive add

Make an archive: the unit of deletion of one import

| Argument or flag | Description |
| --- | --- |
| `--owner <OWNER>` | The record the import belongs to, as kind:id Required. |
| `--name <NAME>` | The name of the archive, such as the name of the export Required. |

## anima file archive remove

Delete an archive with its files and every record that came from it

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The archive's ID |

## anima extraction

The proposals of an extraction (list, propose, confirm, reject)

## anima extraction list

List the proposals of a record, or of every record

| Argument or flag | Description |
| --- | --- |
| `--owner <OWNER>` | The record, as kind:id; every record when not given |
| `--state <STATE>` | Only the proposals in this state Values: `proposed`, `confirmed`, `rejected`. |

## anima extraction propose

Store the typed fields of one extraction as a proposal

| Argument or flag | Description |
| --- | --- |
| `--owner <OWNER>` | The record the proposal is for, as kind:id Required. |
| `--form <FORM>` | What the extension asked for, in lower snake case, such as book Required. |
| `--extension <EXTENSION>` | The key of the extension that asked for the form, such as library Required. |
| `--origin <ORIGIN>` | Where the extraction ran Values: `client`, `hub`. Required. |
| `--attachment <ATTACHMENT>` | The file it was read from (see `anima file list`) |
| `--fields <FIELDS>` | The typed fields, as a JSON list Required. |

## anima extraction confirm

Confirm a proposal with the fields as you leave them

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The proposal's ID (see `anima extraction list`) |
| `--fields <FIELDS>` | The fields as you leave them, as a JSON list; they are what the record is made from Required. |

## anima extraction reject

Reject a proposal: no record is made from it

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The proposal's ID |

## anima place

Places: where things are (list, show, add, set, merge, split, remove, site)

## anima place list

List the places that are not merged

## anima place show

Show one place. A merged place shows the place it was merged into

| Argument or flag | Description |
| --- | --- |
| `<ID>` |  |

## anima place add

Add a place

| Argument or flag | Description |
| --- | --- |
| `--name <NAME>` | The name (one line of 1 to 120 characters) |
| `--parent <PARENT>` | The place this one is inside. A place inside another has no centre and no radius |
| `--latitude <LATITUDE>` |  |
| `--longitude <LONGITUDE>` |  |
| `--radius-m <RADIUS_M>` | How far the place reaches, in metres (1 to 100000) |
| `--category <CATEGORY>` | home, work, site, shop, leisure, travel, storage or other |
| `--icon <ICON>` | The name of an icon, such as `house` |
| `--alias <ALIASES>` | Another name for the place. Repeat for more; on `set` the list replaces the old one You can give it more than once. |
| `--geocoder-name <GEOCODER_NAME>` | A name from a geocoder. It never replaces the name |

## anima place set

Change a place. A field that you leave out keeps its value

| Argument or flag | Description |
| --- | --- |
| `<ID>` |  |
| `--name <NAME>` | The name (one line of 1 to 120 characters) |
| `--parent <PARENT>` | The place this one is inside. A place inside another has no centre and no radius |
| `--latitude <LATITUDE>` |  |
| `--longitude <LONGITUDE>` |  |
| `--radius-m <RADIUS_M>` | How far the place reaches, in metres (1 to 100000) |
| `--category <CATEGORY>` | home, work, site, shop, leisure, travel, storage or other |
| `--icon <ICON>` | The name of an icon, such as `house` |
| `--alias <ALIASES>` | Another name for the place. Repeat for more; on `set` the list replaces the old one You can give it more than once. |
| `--geocoder-name <GEOCODER_NAME>` | A name from a geocoder. It never replaces the name |
| `--top-level` | Take the place out of its parent; needs --latitude, --longitude and --radius-m |
| `--no-geocoder-name` | Remove the name from a geocoder |
| `--no-aliases` | Remove every other name of the place |

## anima place merge

Move every reference of one place to another and keep the other

| Argument or flag | Description |
| --- | --- |
| `<FROM>` |  |
| `<INTO>` |  |

## anima place split

Make a new top-level place (the fields) and move the named references of a place to it

| Argument or flag | Description |
| --- | --- |
| `<ID>` |  |
| `--name <NAME>` | The name (one line of 1 to 120 characters) |
| `--parent <PARENT>` | The place this one is inside. A place inside another has no centre and no radius |
| `--latitude <LATITUDE>` |  |
| `--longitude <LONGITUDE>` |  |
| `--radius-m <RADIUS_M>` | How far the place reaches, in metres (1 to 100000) |
| `--category <CATEGORY>` | home, work, site, shop, leisure, travel, storage or other |
| `--icon <ICON>` | The name of an icon, such as `house` |
| `--alias <ALIASES>` | Another name for the place. Repeat for more; on `set` the list replaces the old one You can give it more than once. |
| `--geocoder-name <GEOCODER_NAME>` | A name from a geocoder. It never replaces the name |
| `--child <CHILDREN>` | A child place to move. Repeat for more You can give it more than once. |
| `--site <SITES>` | A site to move. Repeat for more You can give it more than once. |
| `--link <LINKS>` | A record link to move. Repeat for more You can give it more than once. |

## anima place remove

Delete a place. With references, give a replacement: the place is then merged into it

| Argument or flag | Description |
| --- | --- |
| `<ID>` |  |
| `--replacement <REPLACEMENT>` |  |

## anima place site

Link a site to a place, or with no place remove the link

| Argument or flag | Description |
| --- | --- |
| `<SITE>` |  |
| `<PLACE>` |  |

## anima location

Location samples of your phone and the context of a file transfer (list, import, token, context)

## anima location list

List the samples observed in a span of time, oldest first

| Argument or flag | Description |
| --- | --- |
| `--from <FROM>` | Start of the span (RFC 3339, such as 2026-11-01T00:00:00Z); one day before --to when not given |
| `--to <TO>` | End of the span (RFC 3339); now when not given. A span is at most 31 days |
| `--first <FIRST>` | The most samples, 1 to 1000 Default: `1000`. |

## anima location import

Send the samples of a file to the hub; safe to repeat

| Argument or flag | Description |
| --- | --- |
| `<FILE>` | The file of samples |

## anima location token

The ingest tokens of the OwnTracks app (add, list, revoke)

## anima location token add

Make a token and show it one time. Put it in the OwnTracks app as the password

| Argument or flag | Description |
| --- | --- |
| `<NAME>` | A name for the token, such as the phone that will use it |
| `--to-file <PATH>` | Write the secret to this file (mode 0600) instead of standard output |
| `--force` | Replace the --to-file file when it already exists |

## anima location token list

List the tokens, without their values

## anima location token revoke

Revoke a token: the hub refuses it from now on

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The token's ID (see `anima location token list`) |

## anima location context

Show the context of a file transfer event: the devices, their places and the operator

| Argument or flag | Description |
| --- | --- |
| `<EVENT>` | The ID of the transfer event (see `anima event list`) |

## anima reminder

Reminder rules and their firings (list, show, add, set, remove, enable, disable, test, firings, snooze, ack)

## anima reminder list

List the rules

## anima reminder show

Show one rule

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The rule's ID (see `anima reminder list`) |

## anima reminder add

Make a rule

| Argument or flag | Description |
| --- | --- |
| `--name <NAME>` | The name (one line of 1 to 80 characters) |
| `--message <MESSAGE>` | The text of the reminder; {title} is the title of what it is about |
| `--trigger <TRIGGER>` | The trigger, as JSON |
| `--unless <UNLESS>` | The condition that stops the reminder, as JSON; on `set`, `null` removes it |
| `--cooldown-minutes <COOLDOWN_MINUTES>` | Minutes between two reminders of the rule, 1 to 10080 |
| `--daily-limit <DAILY_LIMIT>` | The most reminders of the rule in one day, 1 to 100 |
| `--channel <CHANNELS>` | A notification channel, by ID. Repeat for more; on `set` the list replaces the old one You can give it more than once. |
| `--default-channels` | On `set`: use each channel that is on by default |
| `--disabled` | Make the rule off |

## anima reminder set

Change a rule: only what you give changes. A reminder that was due before is not sent

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The rule's ID |
| `--name <NAME>` | The name (one line of 1 to 80 characters) |
| `--message <MESSAGE>` | The text of the reminder; {title} is the title of what it is about |
| `--trigger <TRIGGER>` | The trigger, as JSON |
| `--unless <UNLESS>` | The condition that stops the reminder, as JSON; on `set`, `null` removes it |
| `--cooldown-minutes <COOLDOWN_MINUTES>` | Minutes between two reminders of the rule, 1 to 10080 |
| `--daily-limit <DAILY_LIMIT>` | The most reminders of the rule in one day, 1 to 100 |
| `--channel <CHANNELS>` | A notification channel, by ID. Repeat for more; on `set` the list replaces the old one You can give it more than once. |
| `--default-channels` | On `set`: use each channel that is on by default |

## anima reminder remove

Delete a rule with its firings

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The rule's ID (see `anima reminder list`) |

## anima reminder enable

Set a rule on

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The rule's ID (see `anima reminder list`) |

## anima reminder disable

Set a rule off: it fires nothing, and a reminder that waits is not sent

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The rule's ID (see `anima reminder list`) |

## anima reminder test

Send the rule one time, in the next minute; no cooldown and no limit apply

| Argument or flag | Description |
| --- | --- |
| `<ID>` | The rule's ID (see `anima reminder list`) |

## anima reminder firings

List the firings, newest first

| Argument or flag | Description |
| --- | --- |
| `--rule <RULE>` | Only the firings of this rule |
| `--state <STATE>` | Only the firings in this state Values: `pending`, `sent`, `suppressed`, `snoozed`, `acknowledged`. |
| `--first <FIRST>` | The most firings, 1 to 200 Default: `200`. |

## anima reminder snooze

Snooze a reminder that was sent: it is sent again after the minutes

| Argument or flag | Description |
| --- | --- |
| `<FIRING>` | The firing's ID (see `anima reminder firings`) |
| `<MINUTES>` | Minutes until it is sent again, 1 to 10080 |

## anima reminder ack

Acknowledge a reminder that was sent: it is not sent again

| Argument or flag | Description |
| --- | --- |
| `<FIRING>` | The firing's ID |

## anima reminder watch

Print one line for each reminder when it is sent. While this runs, the hub sends no reminder to a notification channel

## anima sealed-record

The opaque bytes of records that a client sealed with the vault key (show, store, remove). No command opens a record

## anima sealed-record show

Show the sealed record of a record: its size and times; with --json the bytes as base64, or with --to-file the sealed bytes in a file

| Argument or flag | Description |
| --- | --- |
| `<OWNER>` | The record that the bytes belong to, as kind:id |
| `--to-file <TO_FILE>` | Write the sealed bytes to this file (it must not exist) |

## anima sealed-record store

Store sealed bytes for a record; bytes stored before for it are replaced

| Argument or flag | Description |
| --- | --- |
| `<OWNER>` | The record that the bytes belong to, as kind:id |
| `--extension <EXTENSION>` | The key of the extension that owns the record Required. |
| `--from-file <FROM_FILE>` | The file of the sealed bytes, or - for standard input; at most 1 MiB Required. |
| `--index-file <INDEX_FILE>` | The file of the sealed search index, at most 1 MiB |
| `--key-id <KEY_ID>` | The SHA-256 of the vault key as base64 (32 bytes). It is not the key Required. |

## anima sealed-record remove

Delete the sealed record of a record

| Argument or flag | Description |
| --- | --- |
| `<OWNER>` | The record that the bytes belong to, as kind:id |

## anima auth

Sign in and out (login, logout, status)

## anima auth login

Sign in to the hub and keep the token in the key store

| Argument or flag | Description |
| --- | --- |
| `--with-token` | Read an API key (anima_...) from standard input instead of browser approval |
| `--hosted` | Approve this remote computer using your Anima account in a browser |
| `--web` | Open the approval page without asking, when input is interactive |
| `--computer <COMPUTER>` | The name shown when approving this computer |

## anima auth adopt

Take the token that the Anima.ing application gives on standard input, for the hub of --hub, and make that hub the current context. The app runs it; a person runs `anima auth login`

| Argument or flag | Description |
| --- | --- |
| `<INPUT>` | `-`: the token is on standard input, and only there Values: `-`. |
| `--app-session` | The app provides its session; issue and store a linked CLI credential atomically |

## anima auth logout

End the stored login token at the hub and delete it here

| Argument or flag | Description |
| --- | --- |
| `--forget-on-error` | Remove the local credential even if the hub is unreachable (used by the app) |

## anima auth status

Show the hub, the user and the kind of token

## anima auth sessions

List command-line sessions. Remote sessions have no automatic expiry

| Argument or flag | Description |
| --- | --- |
| `--offset <OFFSET>` | Default: `0`. |

## anima auth revoke

Revoke a session listed by auth sessions

| Argument or flag | Description |
| --- | --- |
| `<ID>` |  |

## anima context

Named hubs (list, add, use, remove)

## anima context list

List the contexts; the current one is marked

## anima context add

Add a context for a hub

| Argument or flag | Description |
| --- | --- |
| `<NAME>` |  |
| `<HUB>` | The hub origin, such as https://hub.anima.ing |
| `--use` | Make it the current context |

## anima context use

Make a context the current one

| Argument or flag | Description |
| --- | --- |
| `<NAME>` |  |

## anima context remove

Remove a context (its stored token stays; `anima auth logout` deletes it)

| Argument or flag | Description |
| --- | --- |
| `<NAME>` |  |

## anima api

Send a GraphQL document and print the hub's answer

| Argument or flag | Description |
| --- | --- |
| `<DOCUMENT>` | The file with the GraphQL document, or - for standard input |
| `--variables <FILE>` | A file with the variables as a JSON object, or - for standard input |

## anima mcp

An MCP server on standard input and output for coding agents, and its permissions

| Argument or flag | Description |
| --- | --- |
| `--toolsets <TOOLSETS>` | List only the tools of these sets, comma separated Values: `devices`, `checks`, `maintenance`, `events`, `sessions`, `notifications`, `web`, `models`, `releases`, `vpn`, `retention`, `link`, `extensions`, `sources`, `projects`, `repositories`, `timeline`, `records`, `agents`. You can give it more than once. |
| `--allow-write <ALLOW_WRITE>` | Allow the change tools with no saved state: in every set, or in the sets named Values: `devices`, `checks`, `maintenance`, `events`, `sessions`, `notifications`, `web`, `models`, `releases`, `vpn`, `retention`, `link`, `extensions`, `sources`, `projects`, `repositories`, `timeline`, `records`, `agents`. You can give it more than once. |
| `--read-only` | Turn every change tool off, whatever is saved |
| `--no-shortening` | Give each answer whole in this run, whatever `anima mcp shortening` saved (SHA-017) |

## anima mcp doctor

Check MCP startup and tool discovery with the stored sign-in and a reduced environment

## anima mcp permissions

Show or save each tool's state: allow, ask or off

## anima mcp permissions show

Show each tool and its saved state for this hub: allow, ask or off

## anima mcp permissions set

Save tool states for this hub; `anima mcp` uses them at every start

| Argument or flag | Description |
| --- | --- |
| `--allow <TOOLS|SETS>` | Allow these tools or tool sets, comma separated You can give it more than once. |
| `--ask <TOOLS|SETS>` | Ask the operator before each call of these tools or tool sets You can give it more than once. |
| `--off <TOOLS|SETS>` | Turn these tools or tool sets off You can give it more than once. |
| `--allow-all` | Allow every tool (or those of --toolset and --kind). Unless --kind read, it asks for confirmation (or --yes): it turns change tools on |
| `--ask-all` | Ask before each call of every tool (or those of --toolset and --kind) |
| `--off-all` | Turn every tool off (or those of --toolset and --kind) |
| `--toolset <TOOLSET>` | Only the tools of this set, for --allow-all, --ask-all or --off-all Values: `devices`, `checks`, `maintenance`, `events`, `sessions`, `notifications`, `web`, `models`, `releases`, `vpn`, `retention`, `link`, `extensions`, `sources`, `projects`, `repositories`, `timeline`, `records`, `agents`. |
| `--kind <KIND>` | Only the tools of this kind, for --allow-all, --ask-all or --off-all Values: `read`, `change`. |
| `--read-only` | Turn every change tool off: --off-all --kind change |

## anima mcp permissions reset

Forget this hub's saved states: read tools allow, change tools off

## anima mcp agents

List each coding agent this program knows, and whether it starts `anima mcp`

## anima mcp install

Put the entry `anima` into each coding agent on this computer

| Argument or flag | Description |
| --- | --- |
| `--agent <ID>` | Only these agents, by the id that `anima mcp agents` shows; all that are on this computer when absent You can give it more than once. |
| `--dry-run` | Print each file and each command line that would be touched, and change nothing |
| `--command <PATH>` | The `anima` program that the agents start; the program that runs this command when absent |
| `--force` | For uninstall: also take out an entry `anima` that starts a different program |

## anima mcp uninstall

Take the entry `anima` out of each coding agent again

| Argument or flag | Description |
| --- | --- |
| `--agent <ID>` | Only these agents, by the id that `anima mcp agents` shows; all that are on this computer when absent You can give it more than once. |
| `--dry-run` | Print each file and each command line that would be touched, and change nothing |
| `--command <PATH>` | The `anima` program that the agents start; the program that runs this command when absent |
| `--force` | For uninstall: also take out an entry `anima` that starts a different program |

## anima mcp shortening

Shorten long answers, measure the saving, or read the original of one (SHA-015 to SHA-018)

## anima mcp shortening show

Show if the MCP server shortens long answers, and what the store holds

## anima mcp shortening on

Shorten long answers of the MCP server: rows that say the same are left out, never a row that reports a fault. The server reads this at its start

## anima mcp shortening off

Give each answer whole

## anima mcp shortening measure

Print, for each tool, the size of its shortened answers before and after

## anima mcp shortening original

Print the whole answer behind a handle

| Argument or flag | Description |
| --- | --- |
| `<HANDLE>` | The handle from the field `shortened` of an answer |

## anima mcp shortening originals

List the stored originals, the oldest first

## anima mcp shortening clear

Remove each stored original

## anima mcp shortening try

Shorten the answer in a JSON file and print the sizes; nothing is stored or sent

| Argument or flag | Description |
| --- | --- |
| `<FILE>` | A file with one JSON object: the answer of a tool |
| `--answer` | Print the shortened answer in place of the sizes |

## anima completion

Print shell completion

| Argument or flag | Description |
| --- | --- |
| `<SHELL>` | Values: `bash`, `elvish`, `fish`, `powershell`, `zsh`. |

## anima snapshot

Scratch refs of the working tree on the forge (push, list, delete); git only, no hub

## anima snapshot push

Commit the working tree and push it to refs/anima/wip/\<id\>; the index, branch and stash stay

| Argument or flag | Description |
| --- | --- |
| `--remote <NAME>` | The git remote of the forge Default: `origin`. |

## anima snapshot list

List the scratch refs on the remote

| Argument or flag | Description |
| --- | --- |
| `--remote <NAME>` | The git remote of the forge Default: `origin`. |

## anima snapshot delete

Delete one scratch ref on the remote (it confirms; --yes skips the question)

| Argument or flag | Description |
| --- | --- |
| `<REF>` | A ref under refs/anima/wip/, or the id after it |
| `--remote <NAME>` | The git remote of the forge Default: `origin`. |
