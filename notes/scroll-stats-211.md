[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/scroll-stats-211) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...681b543b6cfc29f7804c3e9b9ab4d4e3bc95bf31) · [#211](https://github.com/FiveNine/truekeys/issues/211) · [#93](https://github.com/FiveNine/truekeys/issues/93)

# 04 · Route wheel input to statistics over a background map

Statistics can consume the front-end vertical axis while a map remains visible behind the page. Use the active page controls to select the destination and exclude actual map actions. Respect remapped directions, explicit wheel or axis bindings and deliberate unbinds. This branch does not change phone navigation.

## In-game evidence · LMB 0.8.1 Mousse

On LMB the original list stayed still. After the change, scrolling moved from the profile to strength and cardio and back. Pressing M opened the actual world map and the wheel zoomed it. A single very short M press in a later indoor run failed to open the map. This branch makes no claim about missed taps.

The gameplay evidence comes from an automated session with an integrated build. Independent player confirmation on this standalone branch is still pending.

## Windows checks

**4 Rust tests passed.** See [test setup](../README.md#test-setup) for the Windows prerequisites.

From the repository root

```sh
cargo test --locked -p truekeys-controls pause_scroll::tests -- --test-threads 1
```

<details>
<summary>Focused tests</summary>

- `pause_scroll::tests::character_tab_wins_over_map_camera_but_not_active_map_inputs`
- `pause_scroll::tests::respects_overrides_unbinds_and_explicit_scroll_bindings`
- `pause_scroll::tests::shipped_wheel_controls_scroll_both_ways_without_a_second_binding`
- `pause_scroll::tests::wheel_and_arrows_follow_the_resolved_layout_and_cancel`

</details>

## Next checks

- [ ] Switch rapidly between the map and statistics for both characters.
- [ ] Check arrow keys, reversed scrolling, explicit unbinds and an unrelated tab.

## Integration notes

No change to the default `truekeys.ini`.

Local Git merge checks found overlapping edits. Resolve these against the current base and rerun the relevant tests before combining.

- [photo-245](photo-245.md) in `crates/controls/src/hooks.rs`

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`681b543`](https://github.com/cxy0072019-sketch/truekeys/commit/681b543b6cfc29f7804c3e9b9ab4d4e3bc95bf31) · 1 commit

- [`crates/controls/src/hooks.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/681b543b6cfc29f7804c3e9b9ab4d4e3bc95bf31/crates/controls/src/hooks.rs)
- [`crates/controls/src/lib.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/681b543b6cfc29f7804c3e9b9ab4d4e3bc95bf31/crates/controls/src/lib.rs)
- [`crates/controls/src/pause_scroll.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/681b543b6cfc29f7804c3e9b9ab4d4e3bc95bf31/crates/controls/src/pause_scroll.rs)
