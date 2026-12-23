[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/vehicle-talk-209) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...36e586a76a5bb6570d3614f24c7a90959229012b) · [#209](https://github.com/FiveNine/truekeys/issues/209) · [#166](https://github.com/FiveNine/truekeys/issues/166) · [#211](https://github.com/FiveNine/truekeys/issues/211)

# 10 · Separate timed vehicle prompts from passenger targeting

Holding E for a timed interaction could open the passenger layer first. On the upstream preset, keep E on contextual interactions and move vehicle lock-on and replies to O. Preserve horn behavior and suppress the reply layer in aircraft. [PR 231](https://github.com/FiveNine/truekeys/pull/231) addresses a different confirmation prompt. Recheck the two branches together before changing vehicle defaults.

## In-game evidence · LMB 0.8.1 Mousse

An earlier LMB build routed motorcycle E and O separately. Scrolling switched radio stations. Car throttle and the then-current horn binding were checked separately. The integrated car layout differed from upstream and changed again during the nitrous work. There was no passenger or drive-through prompt in that run.

The gameplay evidence comes from an automated session with an integrated build. Independent player confirmation on this standalone branch is still pending.

## Windows checks

**1 Rust test and 61 installer tests passed.** See [test setup](../README.md#test-setup) for the Windows prerequisites.

From the repository root

```sh
cargo test --locked -p truekeys-controls vehicle_interact_does_not_activate -- --test-threads 1
```

<details>
<summary>Focused tests</summary>

- `config::tests::vehicle_interact_does_not_activate_lock_on_or_replies`

</details>

From `installer/` with its matching DLL beside the test executable

```sh
cargo test --locked -- --test-threads 1
```

## Next checks

- [ ] On the upstream preset, repeat a passenger reply, taxi skip and timed food order.
- [ ] Try the bicycle challenge and verify aircraft controls. Check for overlap with vehicle confirmation changes.

## Integration notes

Changes the stock preset. The previous default is included under `config/previous/`. Recheck migration if another preset change lands first.

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`36e586a`](https://github.com/cxy0072019-sketch/truekeys/commit/36e586a76a5bb6570d3614f24c7a90959229012b) · 2 commits

- [`config/previous/059-19ec449.ini`](https://github.com/cxy0072019-sketch/truekeys/blob/36e586a76a5bb6570d3614f24c7a90959229012b/config/previous/059-19ec449.ini)
- [`config/truekeys.ini`](https://github.com/cxy0072019-sketch/truekeys/blob/36e586a76a5bb6570d3614f24c7a90959229012b/config/truekeys.ini)
- [`crates/controls/src/config.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/36e586a76a5bb6570d3614f24c7a90959229012b/crates/controls/src/config.rs)
- [`crates/controls/src/lib.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/36e586a76a5bb6570d3614f24c7a90959229012b/crates/controls/src/lib.rs)
- [`installer/src/editor/model.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/36e586a76a5bb6570d3614f24c7a90959229012b/installer/src/editor/model.rs)
