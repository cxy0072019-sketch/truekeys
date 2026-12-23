[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/meter-layout) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...e0dcff13febe7f70927bf8da434fe2d35def70b1) · [#230](https://github.com/FiveNine/truekeys/issues/230)

# 02 · Scale and center pressure bars in the active UI area

A visible pressure display could sit under a corner overlay or get clipped when the UI grid and design canvas differed. Both pressure displays now use the same uniform scale and centering calculation. Invalid dimensions fall back to the original canvas. Input sensitivity and host detection stay unchanged.

## In-game evidence · LMB 0.8.1 Mousse

The initial 4K run showed overlap with F9. In later windowed runs both the centered pressure display and the performance overlay were visible. The LMB test build also included [host detection](lmb-meter-230.md). A same-resolution 4K before/after comparison and ultrawide testing are still pending.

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
- `meter::tests::center_and_scale_on_the_actual_view`
- `meter::tests::gym_reps_stay_joined`
- `meter::tests::key_labels`
- `meter::tests::letters_are_all_there`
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

- [ ] Compare both displays at the same resolution before and after, including a high-DPI window.
- [ ] Change resolution while the meter is active and check both split and linked layouts.

## Integration notes

No change to the default `truekeys.ini`.

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`e0dcff1`](https://github.com/cxy0072019-sketch/truekeys/commit/e0dcff13febe7f70927bf8da434fe2d35def70b1) · 1 commit

- [`crates/controls/src/lib.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/e0dcff13febe7f70927bf8da434fe2d35def70b1/crates/controls/src/lib.rs)
- [`crates/controls/src/meter.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/e0dcff13febe7f70927bf8da434fe2d35def70b1/crates/controls/src/meter.rs)
