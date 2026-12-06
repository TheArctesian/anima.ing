# Third-party notices for device leasing

This register covers ports made under THR-182 of the [agent threads proposal](docs/proposals/agent-threads.md#4164-requirements-direction-decided-by-r-439-not-approved-as-a-whole). The project-specific notices below were checked against the listed revisions on 2026-12-05.

- Simlock uses the MIT License. Its copyright line is “Copyright (c) 2026 Szymon Chmal.” The upstream tree also contains separate notices for the vendored screen-capture and scrcpy code. [License](https://github.com/callstackincubator/simlock/blob/4bfc744e2760a6f007f203f83832bb3806a9e895/LICENSE.md) · [Upstream tree](https://github.com/callstackincubator/simlock/tree/4bfc744e2760a6f007f203f83832bb3806a9e895)
- agent-device uses the MIT License. Its copyright line is “Copyright (c) 2026 Callstack.” The checked revision has separate license files for its proxy and Apple snapshot bridge. [License](https://github.com/callstack/agent-device/blob/dcb78c4160ffb2b7ceb8d28479c34f150fe9160d/LICENSE) · [Upstream tree](https://github.com/callstack/agent-device/tree/dcb78c4160ffb2b7ceb8d28479c34f150fe9160d)
- serve-sim uses Apache License 2.0. The checked revision has the standard license text with a template copyright line and no separate NOTICE file. Keep the copyright and notice text of each source file used. [License](https://github.com/EvanBacon/serve-sim/blob/5d75ec4a1248de58d3fea785649de126c186e6e2/LICENSE) · [Upstream tree](https://github.com/EvanBacon/serve-sim/tree/5d75ec4a1248de58d3fea785649de126c186e6e2)

The repository carries the [Apache License 2.0 text](crates/shortening/LICENSE-APACHE).

| Anima file | Upstream path and revision | License | Copyright and notice |
| --- | --- | --- | --- |
| [iOS simulator lifecycle](crates/daemon/src/device_leases/ios/simulator.rs) | Simlock [simulator-boot.ts](https://github.com/callstackincubator/simlock/blob/4bfc744e2760a6f007f203f83832bb3806a9e895/src/drivers/ios/simulator-boot.ts), [simctl.ts](https://github.com/callstackincubator/simlock/blob/4bfc744e2760a6f007f203f83832bb3806a9e895/src/drivers/ios/simctl.ts), and [seeds.ts](https://github.com/callstackincubator/simlock/blob/4bfc744e2760a6f007f203f83832bb3806a9e895/src/drivers/ios/seeds.ts) | MIT | Copyright (c) 2026 Szymon Chmal. [License and notice](crates/daemon/src/device_leases/ios/NOTICE). |
