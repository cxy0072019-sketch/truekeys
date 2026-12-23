[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/live-rebind) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...0508c05780062558567cdeb3f92fe7bd591983e2)

# 13 · Refresh action prompts after an input source changes

The active input source can change even when the device stays the same. Combine pending route changes and refresh listeners once after the update, using the existing bounded refresh path and supported-build check. The restriction on editing live native bindings still applies.

## In-game evidence · LMB 0.8.1 Mousse

One earlier LMB run crashed after an experimental binding collided with a reserved key. Stale listeners are a hypothesis. In a later run two changes to a non-native option refreshed the displayed prompt and M opened the world map. Neither observation proves that the crash has been fixed.

The gameplay evidence comes from an automated session with an integrated build. Independent player confirmation on this standalone branch is still pending.

## Windows checks

**9 Rust tests passed.** See [test setup](../README.md#test-setup) for the Windows prerequisites.

From the repository root

```sh
cargo test --locked -p truekeys-controls device::tests -- --test-threads 1
```

<details>
<summary>Focused tests</summary>

- `device::tests::a_controller_takes_over_once_the_keys_are_quiet`
- `device::tests::a_different_registry_check_never_requests_a_write`
- `device::tests::a_host_that_makes_a_stick_of_the_mouse_never_looks_like_a_controller`
- `device::tests::a_key_takes_the_game_back_at_once`
- `device::tests::live_remaps_rearm_listeners_without_a_pad_change`
- `device::tests::pad_input_with_or_right_after_a_key_is_the_hosts_stand_in`
- `device::tests::reset_goes_back_to_the_keys`
- `device::tests::the_listeners_are_filed_again_until_the_routing_is_rebuilt`
- `device::tests::the_mouse_takes_the_game_back_when_moved_not_when_bumped`

</details>

## Next checks

- [ ] Review the supported-build check and test controller handoff with a visible prompt.
- [ ] Use a supported non-native option for a live check. Keep this candidate on hold until the original failure is understood.

## Integration notes

No change to the default `truekeys.ini`.

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`0508c05`](https://github.com/cxy0072019-sketch/truekeys/commit/0508c05780062558567cdeb3f92fe7bd591983e2) · 1 commit

- [`crates/controls/src/device.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/0508c05780062558567cdeb3f92fe7bd591983e2/crates/controls/src/device.rs)
- [`crates/controls/src/lib.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/0508c05780062558567cdeb3f92fe7bd591983e2/crates/controls/src/lib.rs)
- [`docs/research/native-input-notes.md`](https://github.com/cxy0072019-sketch/truekeys/blob/0508c05780062558567cdeb3f92fe7bd591983e2/docs/research/native-input-notes.md)
