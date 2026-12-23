[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/vehicle-boost-183) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...e5348c4bec58c2f62e6383d9553d32b4170317cd) · [#183](https://github.com/FiveNine/truekeys/issues/183)

# 17 · Read nitrous and horn from separate native actions

A charged car could spend nitrous when the driver used the horn under throttle. For a local keyboard driver, read `VEH_CAR_BOOST` separately from `VEH_HORN`. The game still decides equipment, cooldown, throttle and consumption. Keep the original handling for shared or absent mappings and for controller input. Upstream defaults stay **B for boost and G for horn**.

## In-game evidence · LMB 0.8.1 Mousse

On a nitrous-equipped Banshee, each trial started at 100% with trainer boost off. Scripted input used the same vehicle routing source in LMB 0.8.1. The host focus handling differs. These are minimum charge readings, not speed measurements.

| Layout | W + B | W + E | W + G |
| --- | ---: | ---: | ---: |
| Stock | 72.8% | 100% | 100% |
| Boost remapped to E | 100% | 76.6% | 100% |

The remapped G trial sounded the horn. The old shared route had consumed charge on horn input. Hold durations varied. The E layout is a remap check only.

The gameplay evidence comes from an automated session with an integrated build. Independent player confirmation on this standalone branch is still pending.

## Windows checks

**164 Rust and 5 patcher tests passed.** This includes 118 controls, 43 runtime and three host tests. One Linux-only Wayland test was filtered out on Windows. The stock test runner has previously exited unexpectedly at high concurrency, so this run used one test thread. See [test setup](../README.md#test-setup) for the Windows prerequisites.

From the repository root

```sh
cargo test --locked -p truekeys-host -p truekeys-controls -p truekeys-runtime -- --test-threads 1 --skip a_display_is_known_by_its_own_fields
```

<details>
<summary>Boost-specific tests</summary>

- `vehicle_boost::tests::only_this_drivers_eligible_query_replaces_the_shared_button`
- `vehicle_boost::tests::respects_custom_car_layers_and_missing_bindings`
- `vehicle_boost::tests::respects_remaps_and_hands_control_back`

</details>

From the repository root

```sh
python -m unittest discover -s patcher
```

## Next checks

- [ ] Repeat taps and holds with stock and remapped bindings, including a car without the upgrade.
- [ ] Check the alternate boost mode, passenger state and a physical controller. Repeat on the standalone loader and VODKA before proposing a merge.

## Integration notes

No change to the default `truekeys.ini`.

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`e5348c4`](https://github.com/cxy0072019-sketch/truekeys/commit/e5348c4bec58c2f62e6383d9553d32b4170317cd) · 1 commit

- [`README.md`](https://github.com/cxy0072019-sketch/truekeys/blob/e5348c4bec58c2f62e6383d9553d32b4170317cd/README.md)
- [`crates/controls/src/hooks.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/e5348c4bec58c2f62e6383d9553d32b4170317cd/crates/controls/src/hooks.rs)
- [`crates/controls/src/lib.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/e5348c4bec58c2f62e6383d9553d32b4170317cd/crates/controls/src/lib.rs)
- [`crates/controls/src/vehicle_boost.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/e5348c4bec58c2f62e6383d9553d32b4170317cd/crates/controls/src/vehicle_boost.rs)
