[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/viewfinder-248) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...04a5f23960d57deae1d062c46c6eed4afece6ea4) · [#248](https://github.com/FiveNine/truekeys/issues/248)

# 15 · Keep phone flash toggles from drawing a weapon

Inside the viewfinder, Tab may reach both `GAME_MENU_TAB_LEFT` and `TOGGLE_HOLSTER`. Recognize the shutter and camera actions and exclude broad transition polls. Suppress the holster action and matching wheel layer only for one shared key or its plain alias. Leave separate assignments and explicit macros in place.

## In-game evidence · LMB 0.8.1 Mousse

In LMB the original Tab press also equipped a weapon. In the adapted run Tab switched the light off and back on. Both presses reached only the flash action. After closing the camera, two Tab presses drew and holstered the weapon. No photo was taken. Other reports about C, Y and Space remain outside this change.

The gameplay evidence comes from an automated session with an integrated build. Independent player confirmation on this standalone branch is still pending.

## Windows checks

**3 Rust tests passed.** See [test setup](../README.md#test-setup) for the Windows prerequisites.

From the repository root

```sh
cargo test --locked -p truekeys-controls viewfinder::tests -- --test-threads 1
```

<details>
<summary>Focused tests</summary>

- `viewfinder::tests::exit_blocks_only_the_same_hold_and_yields_to_focus_and_controller_switches`
- `viewfinder::tests::follows_the_current_binding_and_does_not_claim_a_separate_holster_key`
- `viewfinder::tests::shutter_and_camera_commands_exclude_broad_polls_and_transition_frames`

</details>

## Next checks

- [ ] Test remapped and separate flash and holster keys. Close the phone while the key is held.
- [ ] Check return to weapon selection and switching to a physical controller. Recheck alongside [PR 170](https://github.com/FiveNine/truekeys/pull/170), which affects phone browsing.

## Integration notes

No change to the default `truekeys.ini`.

Local Git merge checks found overlapping edits. Resolve these against the current base and rerun the relevant tests before combining.

- [door-243](door-243.md) in `crates/controls/src/hooks.rs`
- [photo-245](photo-245.md) in `crates/controls/src/lib.rs`

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`04a5f23`](https://github.com/cxy0072019-sketch/truekeys/commit/04a5f23960d57deae1d062c46c6eed4afece6ea4) · 1 commit

- [`crates/controls/src/hooks.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/04a5f23960d57deae1d062c46c6eed4afece6ea4/crates/controls/src/hooks.rs)
- [`crates/controls/src/lib.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/04a5f23960d57deae1d062c46c6eed4afece6ea4/crates/controls/src/lib.rs)
- [`crates/controls/src/viewfinder.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/04a5f23960d57deae1d062c46c6eed4afece6ea4/crates/controls/src/viewfinder.rs)
