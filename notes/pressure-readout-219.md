[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/pressure-readout-219) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...806985e68fb3c54abb83db78196fea6ca103dd9a) · [#219](https://github.com/FiveNine/truekeys/issues/219)

# 03 · Show full pressure only at the upper endpoint

At standard sensitivity the count just below maximum can represent 0.998. Rounding to the nearest percent showed 100% too early. Reserve 100% for full pressure and use the same release threshold for the display and the input. Actual pressure, sensitivity and key assignments stay unchanged.

## In-game evidence · LMB 0.8.1 Mousse

Jason completed **8/8** reps at 255 lb in LMB. Timed inputs held both actions and supplied the extra prompt on rep six. Two attempts around half pressure made no progress. One rep counted at a displayed 99%. The game can accept less than 100%. This run does not establish a minimum for every exercise.

The gameplay evidence comes from an automated session with an integrated build. Independent player confirmation on this standalone branch is still pending.

## Windows checks

**15 Rust tests passed.** See [test setup](../README.md#test-setup) for the Windows prerequisites.

From the repository root

```sh
cargo test --locked -p truekeys-controls meter::tests -- --test-threads 1
```

<details>
<summary>Focused tests</summary>

- `meter::tests::a_rep_turn_lets_go_briefly`
- `meter::tests::gym_reps_stay_joined`
- `meter::tests::key_labels`
- `meter::tests::letters_are_all_there`
- `meter::tests::percent_agrees_with_full_and_released_triggers`
- `meter::tests::rings_come_and_go_with_the_drill`
- `meter::tests::sides_by_name`
- `meter::tests::sideways_splits_and_each_way_sets_its_trigger`
- `meter::tests::split_ends_closed_and_let_go`
- `meter::tests::tap_latches_hold_does_not`
- `meter::tests::text_stays_in_the_box`
- `meter::tests::the_drill_by_its_reads`
- `meter::tests::the_drill_splits_the_open_meter`
- `meter::tests::the_picture`
- `meter::tests::the_split_picture`

</details>

## Next checks

- [ ] Repeat with a physical two-button hold and compare the last few counts below maximum.
- [ ] Try linked and split bars, a low-pressure activity and another machine.

## Integration notes

No change to the default `truekeys.ini`.

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`806985e`](https://github.com/cxy0072019-sketch/truekeys/commit/806985e68fb3c54abb83db78196fea6ca103dd9a) · 1 commit

- [`crates/controls/src/hooks.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/806985e68fb3c54abb83db78196fea6ca103dd9a/crates/controls/src/hooks.rs)
- [`crates/controls/src/lib.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/806985e68fb3c54abb83db78196fea6ca103dd9a/crates/controls/src/lib.rs)
- [`crates/controls/src/meter.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/806985e68fb3c54abb83db78196fea6ca103dd9a/crates/controls/src/meter.rs)
