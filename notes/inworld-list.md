[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/inworld-list) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...405a8655b051bf0414808209b55cec470bfccbd5) · [#219](https://github.com/FiveNine/truekeys/issues/219) · [#211](https://github.com/FiveNine/truekeys/issues/211)

# 05 · Keep the wheel on the active gym weight picker

The weight picker can leave the player in the on-foot state. The usual weapon wheel actions can then take priority. Refresh the existing picker visibility check on a wheel event. Borrow menu wheel bindings only for plain weapon-cycle steps and discard queued steps on transitions. Keep disabled menu entries silent.

## In-game evidence · LMB 0.8.1 Mousse

The original log showed weapon-selection input at the rack. Three steps in the adapted version selected **365 → 305 → 255 → 305 lb**. Scrolling outside the picker returned to weapon selection. The submitted single-commit version and the tested development tree have identical file contents.

The gameplay evidence comes from an automated session with an integrated build. Independent player confirmation on this standalone branch is still pending.

## Windows checks

**4 Rust tests passed.** This single-commit export has the same Git tree as the tested development head. See [test setup](../README.md#test-setup) for the Windows prerequisites.

From the repository root

```sh
cargo test --locked -p truekeys-controls picker::tests -- --test-threads 1
```

<details>
<summary>Focused tests</summary>

- `picker::tests::missing_or_disabled_menu_wheel_does_not_equip`
- `picker::tests::picker_reuses_the_menu_wheel_without_replacing_the_whole_foot_chain`
- `picker::tests::picker_survives_redraw_but_rejects_disabled_or_hidden_widgets`
- `picker::tests::the_direction_follows_menu_remaps_and_other_bindings_are_untouched`

</details>

## Next checks

- [ ] Close the picker during a scroll. Check that no weapon changes on exit.
- [ ] Repeat with reversed and disabled wheel bindings and try a food or drink selector.

## Integration notes

No change to the default `truekeys.ini`.

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`405a865`](https://github.com/cxy0072019-sketch/truekeys/commit/405a8655b051bf0414808209b55cec470bfccbd5) · 1 commit

- [`crates/controls/src/lib.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/405a8655b051bf0414808209b55cec470bfccbd5/crates/controls/src/lib.rs)
- [`crates/controls/src/picker.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/405a8655b051bf0414808209b55cec470bfccbd5/crates/controls/src/picker.rs)
