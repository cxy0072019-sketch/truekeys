[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/door-243) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...28e57e5a441a96861138af8790b5d88913de1ede) · [#243](https://github.com/FiveNine/truekeys/issues/243) · [#192](https://github.com/FiveNine/truekeys/issues/192)

# 08 · Isolate the break-in action at a stationary door prompt

The usual punch, draw and attack group could leave a door closed. Require the prompt and both relevant reads, exclude ordinary combat and resolve the configured punch binding. Send one bounded native break-in action on a fresh press, suppress its overlapping sources through release and leave explicit macros alone.

## In-game evidence · LMB 0.8.1 Mousse

At the same wooden door, ordinary clicks and a grouped 1.2-second hold failed. An isolated 170 ms action worked. In two subsequent LMB runs a normal click opened that door, and ordinary melee returned afterward. No claim is made for all doors or scripted locks.

The gameplay evidence comes from an automated session with an integrated build. Independent player confirmation on this standalone branch is still pending.

## Windows checks

**3 Rust tests passed.** See [test setup](../README.md#test-setup) for the Windows prerequisites.

From the repository root

```sh
cargo test --locked -p truekeys-controls door::tests -- --test-threads 1
```

<details>
<summary>Focused tests</summary>

- `door::tests::a_short_click_works_and_a_long_one_does_not_punch_after_entry`
- `door::tests::follows_remapped_punch_keys_and_respects_other_layers`
- `door::tests::needs_the_prompt_and_both_reads_outside_combat`

</details>

## Next checks

- [ ] Try an unlocked door, another breach prompt and an approach while moving.
- [ ] Check prolonged holds, a remapped punch key, grappling, weapons and ordinary attacks away from the prompt.

## Integration notes

No change to the default `truekeys.ini`.

Local Git merge checks found overlapping edits. Resolve these against the current base and rerun the relevant tests before combining.

- [viewfinder-248](viewfinder-248.md) in `crates/controls/src/hooks.rs`

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`28e57e5`](https://github.com/cxy0072019-sketch/truekeys/commit/28e57e5a441a96861138af8790b5d88913de1ede) · 1 commit

- [`crates/controls/src/door.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/28e57e5a441a96861138af8790b5d88913de1ede/crates/controls/src/door.rs)
- [`crates/controls/src/hooks.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/28e57e5a441a96861138af8790b5d88913de1ede/crates/controls/src/hooks.rs)
- [`crates/controls/src/lib.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/28e57e5a441a96861138af8790b5d88913de1ede/crates/controls/src/lib.rs)
- [`crates/runtime/src/glyphs.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/28e57e5a441a96861138af8790b5d88913de1ede/crates/runtime/src/glyphs.rs)
