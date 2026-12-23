# TrueKeys · Maintenance test queue

**17 independent candidates** based on [TrueKeys 0.6.2 · 4393c80](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd). Tracking by [cxy0072019-sketch](https://github.com/cxy0072019-sketch), 23 December 2026.

This is my working list. No batch review is needed. I’ll take one issue at a time, check existing work first and propose a focused change only after validating it against the current upstream build. Branches in this fork are for testing.

**Start here**

1. **Help with the backlog.** Check [LightEastDS’s phone PR](https://github.com/FiveNine/truekeys/pull/170) on the current base, including a nonzero sensitivity setting. Keep the phone fix with its author.
2. **Verify a small change.** Recheck [nitrous and horn](notes/vehicle-boost-183.md) with the standalone loader, a second host and a physical controller. The upstream preset keeps B and G.
3. **Check file safety independently.** Reproduce [binding-file protection](notes/vodka-safe-bindings.md) and [preset mode preservation](notes/host-preset-199.md) with disposable copies before testing in VODKA.

Select a title for the change, observations, exact test command and remaining checks. **Diff** compares just that candidate with its pinned base. The review notes live on this documentation branch so the fix branches stay focused.

## Controls and gameplay

| ID | Change and test notes | Related issue | Evidence so far | Review |
| --- | --- | --- | --- | --- |
| 17 | [Read nitrous and horn from separate native actions](notes/vehicle-boost-183.md) | [#183](https://github.com/FiveNine/truekeys/issues/183) | Charge changed only on the assigned boost key in LMB. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/vehicle-boost-183) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...e5348c4bec58c2f62e6383d9553d32b4170317cd) |
| 08 | [Isolate the break-in action at a stationary door prompt](notes/door-243.md) | [#243](https://github.com/FiveNine/truekeys/issues/243) · [#192](https://github.com/FiveNine/truekeys/issues/192) | One door opened on two separate runs. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/door-243) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...28e57e5a441a96861138af8790b5d88913de1ede) |
| 06 | [Separate deliberate grapple release from grab and reload](notes/grapple-release-215.md) | [#215](https://github.com/FiveNine/truekeys/issues/215) | Free-roam release observed. Story case remains open. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/grapple-release-215) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...5d1e854e4a6490d9beac4bf1a5e015e2e548bb27) |
| 07 | [Offer a held look modifier for the pressure washer](notes/aim-look-207.md) | [#207](https://github.com/FiveNine/truekeys/issues/207) | Axes and modifier tested separately. Physical mouse pending. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/aim-look-207) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...d4105e82a83c9654454cf123c767dec6f78f362c) |
| 10 | [Separate timed vehicle prompts from passenger targeting](notes/vehicle-talk-209.md) | [#209](https://github.com/FiveNine/truekeys/issues/209) · [#166](https://github.com/FiveNine/truekeys/issues/166) · [#211](https://github.com/FiveNine/truekeys/issues/211) | Motorcycle and car inputs checked. Passenger task pending. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/vehicle-talk-209) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...36e586a76a5bb6570d3614f24c7a90959229012b) |
| 09 | [Separate Photo Studio light controls and zoom](notes/photo-245.md) | [#245](https://github.com/FiveNine/truekeys/issues/245) | Lamp axes and integrated zoom observed. Stock zoom keys pending. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/photo-245) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...44bf5ec61435bb1b48acde13df230a38610d102b) |
| 15 | [Keep phone flash toggles from drawing a weapon](notes/viewfinder-248.md) | [#248](https://github.com/FiveNine/truekeys/issues/248) | Two flash toggles. Normal weapon behavior after exit. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/viewfinder-248) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...04a5f23960d57deae1d062c46c6eed4afece6ea4) |

## Pressure display, gym and scrolling

| ID | Change and test notes | Related issue | Evidence so far | Review |
| --- | --- | --- | --- | --- |
| 01 | [Restore the pressure meter on optimized LMB builds](notes/lmb-meter-230.md) | [#230](https://github.com/FiveNine/truekeys/issues/230) · [#179](https://github.com/FiveNine/truekeys/issues/179) | Meter visible with CPU optimization enabled. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/lmb-meter-230) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...b2d0b8e2d75eb1a3387a8aa372337f3269abe20c) |
| 02 | [Scale and center pressure bars in the active UI area](notes/meter-layout.md) | [#230](https://github.com/FiveNine/truekeys/issues/230) | Corner overlap at 4K. Centered in a later windowed run. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/meter-layout) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...e0dcff13febe7f70927bf8da434fe2d35def70b1) |
| 03 | [Show full pressure only at the upper endpoint](notes/pressure-readout-219.md) | [#219](https://github.com/FiveNine/truekeys/issues/219) | 8/8 deadlifts with timed input. No change to exercise rules. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/pressure-readout-219) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...806985e68fb3c54abb83db78196fea6ca103dd9a) |
| 04 | [Route wheel input to statistics over a background map](notes/scroll-stats-211.md) | [#211](https://github.com/FiveNine/truekeys/issues/211) · [#93](https://github.com/FiveNine/truekeys/issues/93) | Stats scrolled both ways. Map zoom remained available. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/scroll-stats-211) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...681b543b6cfc29f7804c3e9b9ab4d4e3bc95bf31) |
| 05 | [Keep the wheel on the active gym weight picker](notes/inworld-list.md) | [#219](https://github.com/FiveNine/truekeys/issues/219) · [#211](https://github.com/FiveNine/truekeys/issues/211) | Three weight changes and a return to weapon selection. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/inworld-list) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...405a8655b051bf0414808209b55cec470bfccbd5) |

## Installation, configuration and tests

| ID | Change and test notes | Related issue | Evidence so far | Review |
| --- | --- | --- | --- | --- |
| 11 | [Preserve VODKA mode when loading a key preset](notes/host-preset-199.md) | [#199](https://github.com/FiveNine/truekeys/issues/199) | Installer regression reproduced. In-game interaction pending. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/host-preset-199) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...24c8c7dd11206e51680a0a0536d58d88454bd249) |
| 12 | [Defer native keys when either preset omits the section](notes/stage-native-section.md) | — | Both missing-section directions reproduced in installer tests. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/stage-native-section) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...82e75b118945350ee9cd14a003ffd122ceec3ed7) |
| 13 | [Refresh action prompts after an input source changes](notes/live-rebind.md) | — | Two refreshes observed. Crash cause unconfirmed. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/live-rebind) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...0508c05780062558567cdeb3f92fe7bd591983e2) |
| 14 | [Restrict the Wayland memory probe test to Linux](notes/windows-wayland-test.md) | — | Windows host tests passed. Linux run pending. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/windows-wayland-test) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...6f29e74c2544ba68197b88c53048240d48ca898e) |
| 16 | [Protect VODKA binding files after incomplete reads or failed writes](notes/vodka-safe-bindings.md) | — | Oversized file preserved in a Windows file test. | [Code](https://github.com/cxy0072019-sketch/truekeys/tree/fix/vodka-safe-bindings) · [Diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...c165a9a23e5d98cd0971fefaa58aae573dc62376) |

## Integration order

Each branch starts at the same base. The following pairs produced text conflicts during local Git checks. Work on the existing phone PR first, then adapt Photo Studio to whichever phone changes land. Rerun input tests after resolving overlaps. A clean textual merge alone tells us nothing about gameplay.

| Candidate | Overlaps with | File |
| --- | --- | --- |
| [scroll-stats-211](notes/scroll-stats-211.md) | [photo-245](notes/photo-245.md) | `crates/controls/src/hooks.rs` |
| [aim-look-207](notes/aim-look-207.md) | [photo-245](notes/photo-245.md) | `crates/controls/src/lib.rs` |
| [door-243](notes/door-243.md) | [viewfinder-248](notes/viewfinder-248.md) | `crates/controls/src/hooks.rs` |
| [photo-245](notes/photo-245.md) | [viewfinder-248](notes/viewfinder-248.md) | `crates/controls/src/lib.rs` |
| [photo-245](notes/photo-245.md) | [PR 170](https://github.com/FiveNine/truekeys/pull/170) | `crates/controls/src/lib.rs` |

The grapple, tool aim, Photo Studio and passenger branches all change default bindings. Preserve the current defaults before each additional change and rerun the installer migration tests. Check J inside and outside the studio. Do not edit live `[native]` bindings manually.

## Test setup

- **Branch checks.** Windows x64, Rust 1.98.1, locked dependencies, one test thread. All 22 targeted invocations completed at the expected test counts. Several suites overlap across branches. Counts are per invocation.
- **Reproduction.** Use a separate Cargo target directory for each candidate. For installer tests, follow the [build instructions](https://github.com/FiveNine/truekeys/blob/4393c80e61ec52fd7d9274233110d6dc6c7fcabd/README.md#build) first. Compile the installer tests with `cargo test --locked --no-run` in `installer/`, pair the test executable with that build’s stand-in DLL named `truekeys.dll`, then run with one test thread. The initial shared-cache run reused stale tests and rejected a mismatched DLL. Those results were discarded.
- **In-game observations.** The earlier Windows LMB 0.8.1 Mousse campaign comprised 17 sessions with automated input and some timed holds, followed by separate vehicle tests. The adapted build includes multiple changes. Individual branch notes identify the specific observations and their limits. The standalone branches have not all been exercised in game. No Linux or full cross-host pass is claimed.
- **Before proposing a fix.** Compare the baseline and candidate on the supported build, test repeated taps and holds on foot and in a car, check mouse input on the phone and in menus, test a remap, and record host versions and untested cases. Keep installation simple and inputs native. Follow [CONTRIBUTING.md](https://github.com/FiveNine/truekeys/blob/main/CONTRIBUTING.md).

The existing [Chapter 5 grate PR](https://github.com/FiveNine/truekeys/pull/143) is tracked separately. Its latest F24 path still needs a standalone game run. No new grate branch is included here.
