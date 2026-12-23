[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/photo-245) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...44bf5ec61435bb1b48acde13df230a38610d102b) · [#245](https://github.com/FiveNine/truekeys/issues/245)

# 09 · Separate Photo Studio light controls and zoom

Detect the studio's combined panel and camera activity over two samples. Use the secondary menu tabs for distance and an editable `[photo]` layer for I/K and J/L. A small alternating horizontal component lets vertical-only input move the lamp when the game ignores it. Preserve real horizontal input, honor camera-off and exit the layer on leaving.

## In-game evidence · LMB 0.8.1 Mousse

Vertical-only input failed twice in the adapted build. With the small horizontal component, I/K moved the lamp vertically. Timed J/L inputs changed horizontal direction. Zoom worked both ways using the existing Mousse wheel route. The standalone PageDown/PageUp route still needs a separate run.

The gameplay evidence comes from an automated session with an integrated build. Independent player confirmation on this standalone branch is still pending.

## Windows checks

**5 Rust and 61 installer tests passed.** See [test setup](../README.md#test-setup) for the Windows prerequisites.

From the repository root

```sh
cargo test --locked -p truekeys-controls photo::tests -- --test-threads 1
```

<details>
<summary>Focused tests</summary>

- `photo::tests::camera_and_vertical_assist_are_scoped_and_release_cleanly`
- `photo::tests::not_a_store_map_or_world_read`
- `photo::tests::remapped_lamp_key_only_shadows_the_world_while_editing`
- `photo::tests::requires_two_samples_even_after_a_pause_or_hint`
- `photo::tests::zoom_follows_secondary_tab_keys`

</details>

From `installer/` with its matching DLL beside the test executable

```sh
cargo test --locked -- --test-threads 1
```

## Next checks

- [ ] Try the stock zoom keys, different lamps and cameras, and a physical mouse.
- [ ] Leave the studio and verify ordinary controls, including J with the grapple change applied.

## Integration notes

Changes the stock preset. The previous default is included under `config/previous/`. Recheck migration if another preset change lands first.

Local Git merge checks found overlapping edits. Resolve these against the current base and rerun the relevant tests before combining.

- [scroll-stats-211](scroll-stats-211.md) in `crates/controls/src/hooks.rs`
- [aim-look-207](aim-look-207.md) in `crates/controls/src/lib.rs`
- [viewfinder-248](viewfinder-248.md) in `crates/controls/src/lib.rs`
- [LightEastDS’s PR 170](https://github.com/FiveNine/truekeys/pull/170) in `crates/controls/src/lib.rs`

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`44bf5ec`](https://github.com/cxy0072019-sketch/truekeys/commit/44bf5ec61435bb1b48acde13df230a38610d102b) · 3 commits

- [`config/previous/059-19ec449.ini`](https://github.com/cxy0072019-sketch/truekeys/blob/44bf5ec61435bb1b48acde13df230a38610d102b/config/previous/059-19ec449.ini)
- [`config/truekeys.ini`](https://github.com/cxy0072019-sketch/truekeys/blob/44bf5ec61435bb1b48acde13df230a38610d102b/config/truekeys.ini)
- [`crates/controls/src/hooks.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/44bf5ec61435bb1b48acde13df230a38610d102b/crates/controls/src/hooks.rs)
- [`crates/controls/src/lib.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/44bf5ec61435bb1b48acde13df230a38610d102b/crates/controls/src/lib.rs)
- [`crates/controls/src/photo.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/44bf5ec61435bb1b48acde13df230a38610d102b/crates/controls/src/photo.rs)
- [`crates/runtime/src/glyphs.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/44bf5ec61435bb1b48acde13df230a38610d102b/crates/runtime/src/glyphs.rs)
- [`installer/src/editor/model.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/44bf5ec61435bb1b48acde13df230a38610d102b/installer/src/editor/model.rs)
