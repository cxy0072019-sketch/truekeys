[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/aim-look-207) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...d4105e82a83c9654454cf123c767dec6f78f362c) · [#207](https://github.com/FiveNine/truekeys/issues/207)

# 07 · Offer a held look modifier for the pressure washer

The washer reads the game's look actions. Camera movement alone may leave the nozzle still. Hold the configured on-foot aim input and `aim_look_key` (default U) to route movement to the look actions. Release the modifier to restore the configured camera. Allow remapping, disabling and conflict checks.

## In-game evidence · LMB 0.8.1 Mousse

Both press orders activated the modifier with remapped aim. In the Chapter 1 mission, timed directional inputs moved the nozzle right and up and a sweep advanced the objective. The automation supplied absolute pointer events, which the raw mouse path ignored. This does **not** verify the complete physical mouse path.

The gameplay evidence comes from an automated session with an integrated build. Independent player confirmation on this standalone branch is still pending.

## Windows checks

**2 Rust and 61 installer tests passed.** See [test setup](../README.md#test-setup) for the Windows prerequisites.

From the repository root

```sh
cargo test --locked -p truekeys-controls tool_aim -- --test-threads 1
```

<details>
<summary>Focused tests</summary>

- `config::tests::tool_aim_cannot_claim_a_bound_key_or_wheel`
- `config::tests::tool_aim_is_held_and_follows_the_configured_key`

</details>

From `installer/` with its matching DLL beside the test executable

```sh
cargo test --locked -- --test-threads 1
```

## Next checks

- [ ] In the mission, hold aim and the modifier and move a physical mouse horizontally and vertically.
- [ ] Try both release orders, ordinary weapon aim, a non-QWERTY layout and a second host.

## Integration notes

Changes the stock preset. The previous default is included under `config/previous/`. Recheck migration if another preset change lands first.

Local Git merge checks found overlapping edits. Resolve these against the current base and rerun the relevant tests before combining.

- [photo-245](photo-245.md) in `crates/controls/src/lib.rs`

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`d4105e8`](https://github.com/cxy0072019-sketch/truekeys/commit/d4105e82a83c9654454cf123c767dec6f78f362c) · 3 commits

- [`config/previous/059-19ec449.ini`](https://github.com/cxy0072019-sketch/truekeys/blob/d4105e82a83c9654454cf123c767dec6f78f362c/config/previous/059-19ec449.ini)
- [`config/truekeys.ini`](https://github.com/cxy0072019-sketch/truekeys/blob/d4105e82a83c9654454cf123c767dec6f78f362c/config/truekeys.ini)
- [`crates/controls/src/config.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/d4105e82a83c9654454cf123c767dec6f78f362c/crates/controls/src/config.rs)
- [`crates/controls/src/lib.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/d4105e82a83c9654454cf123c767dec6f78f362c/crates/controls/src/lib.rs)
- [`installer/src/editor/model.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/d4105e82a83c9654454cf123c767dec6f78f362c/installer/src/editor/model.rs)
- [`installer/src/editor/ops.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/d4105e82a83c9654454cf123c767dec6f78f362c/installer/src/editor/ops.rs)
- [`installer/src/editor/swap.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/d4105e82a83c9654454cf123c767dec6f78f362c/installer/src/editor/swap.rs)
