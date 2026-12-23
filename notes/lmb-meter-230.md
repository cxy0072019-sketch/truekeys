[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/lmb-meter-230) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...b2d0b8e2d75eb1a3387a8aa372337f3269abe20c) · [#230](https://github.com/FiveNine/truekeys/issues/230) · [#179](https://github.com/FiveNine/truekeys/issues/179)

# 01 · Restore the pressure meter on optimized LMB builds

TrueKeys could reject the UI entry point on LMB 0.8.1 while keyboard input continued working. That build changes the lock entry and its paired job-pop site.

Keep the original host checks. Accept the alternative only when **both** sites match and point to distinct executable destinations in the loaded LMB host. No CPU option changes. This patch addresses detection. [Meter placement](meter-layout.md) is separate.

## In-game evidence · LMB 0.8.1 Mousse

The adapted meter appeared at 4K while the corner overlay obscured part of it. In later LMB sessions with the placement change, Left Alt brought up a centered meter alongside F9 and 4× frame generation. The first observation supports detection. The later placement result involves both changes.

The gameplay evidence comes from an automated session with an integrated build. Independent player confirmation on this standalone branch is still pending.

## Windows checks

**3 Rust tests passed.** See [test setup](../README.md#test-setup) for the Windows prerequisites.

From the repository root

```sh
cargo test --locked -p truekeys-controls ui::tests -- --test-threads 1
```

<details>
<summary>Focused tests</summary>

- `ui::tests::meter_accepts_only_the_paired_host_spin_sites`
- `ui::tests::the_movie_is_ours`
- `ui::tests::value_is_48_bytes`

</details>

## Next checks

- [ ] Open and close the meter repeatedly on optimized LMB, then adjust pressure on each bar.
- [ ] Compare with the stock host. Check that an unsupported or partially matching host is rejected.

## Integration notes

No change to the default `truekeys.ini`.

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`b2d0b8e`](https://github.com/cxy0072019-sketch/truekeys/commit/b2d0b8e2d75eb1a3387a8aa372337f3269abe20c) · 1 commit

- [`crates/controls/src/ui.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/b2d0b8e2d75eb1a3387a8aa372337f3269abe20c/crates/controls/src/ui.rs)
- [`crates/host/src/sys.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/b2d0b8e2d75eb1a3387a8aa372337f3269abe20c/crates/host/src/sys.rs)
