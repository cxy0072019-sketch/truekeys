[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/grapple-release-215) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...5d1e854e4a6490d9beac4bf1a5e015e2e548bb27) · [#215](https://github.com/FiveNine/truekeys/issues/215)

# 06 · Separate deliberate grapple release from grab and reload

The previous layout could ask for both a grab and a release. Keep grab, hold and contextual reload on R. Give only `MELEE_GRAPPLE_RELEASE` its own editable binding, J by default. Preserve the previous stock preset for installer upgrades.

## In-game evidence · LMB 0.8.1 Mousse

The same rear takedown succeeded with both layouts. In the controlled free-roam comparison, holding R alone kept the NPC grabbed at about 2.5 seconds. With the same hold plus a 170 ms J press at 1.6 seconds, the NPC was free by that point. The editor showed separate bindings. The original story-specific accidental release was not reproduced reliably.

The gameplay evidence comes from an automated session with an integrated build. Independent player confirmation on this standalone branch is still pending.

## Windows checks

**1 Rust test and 61 installer tests passed.** See [test setup](../README.md#test-setup) for the Windows prerequisites.

From the repository root

```sh
cargo test --locked -p truekeys-controls grapple_release_is_separate -- --test-threads 1
```

<details>
<summary>Focused tests</summary>

- `config::tests::grapple_release_is_separate_from_grab_and_other_controls`

</details>

From `installer/` with its matching DLL beside the test executable

```sh
cargo test --locked -- --test-threads 1
```

## Next checks

- [ ] Repeat the reported encounter several times without pressing release, then release intentionally.
- [ ] Remap release and check reload, ordinary melee, and the separate Photo Studio J context.

## Integration notes

Changes the stock preset. The previous default is included under `config/previous/`. Recheck migration if another preset change lands first.

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`5d1e854`](https://github.com/cxy0072019-sketch/truekeys/commit/5d1e854e4a6490d9beac4bf1a5e015e2e548bb27) · 3 commits

- [`config/previous/059-19ec449.ini`](https://github.com/cxy0072019-sketch/truekeys/blob/5d1e854e4a6490d9beac4bf1a5e015e2e548bb27/config/previous/059-19ec449.ini)
- [`config/truekeys.ini`](https://github.com/cxy0072019-sketch/truekeys/blob/5d1e854e4a6490d9beac4bf1a5e015e2e548bb27/config/truekeys.ini)
- [`crates/controls/src/config.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/5d1e854e4a6490d9beac4bf1a5e015e2e548bb27/crates/controls/src/config.rs)
- [`installer/src/editor/labels.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/5d1e854e4a6490d9beac4bf1a5e015e2e548bb27/installer/src/editor/labels.rs)
- [`installer/src/editor/model.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/5d1e854e4a6490d9beac4bf1a5e015e2e548bb27/installer/src/editor/model.rs)
