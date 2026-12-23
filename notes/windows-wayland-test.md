[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/windows-wayland-test) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...6f29e74c2544ba68197b88c53048240d48ca898e)

# 14 · Restrict the Wayland memory probe test to Linux

The test `a_display_is_known_by_its_own_fields` invokes a Linux-specific memory reader. It can terminate the Windows test process. Guard just that test with `cfg(target_os = "linux")`. No runtime code, bindings or installer behavior change.

## Platform coverage

The original Windows failure occurred in the memory probe. The three applicable host tests completed with the guard and no command-line skip on this branch. The Linux-only test cannot run in this Windows environment. Gameplay does not exercise this change.

## Windows checks

**3 Rust tests passed.** See [test setup](../README.md#test-setup) for the Windows prerequisites.

From the repository root

```sh
cargo test --locked -p truekeys-host -- --test-threads 1
```

<details>
<summary>Focused tests</summary>

- `native::pointer::tests::pointer_events`
- `native::pointer::tests::xi_raw_event_layout`
- `os::tests::a_sony_gamepad_is_told_from_other_devices`

</details>

## Next checks

- [ ] Run the host tests on Linux and verify that the named probe is still collected and passes.
- [ ] Confirm that the normal Windows host command needs no skip flag.

## Integration notes

No change to the default `truekeys.ini`.

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`6f29e74`](https://github.com/cxy0072019-sketch/truekeys/commit/6f29e74c2544ba68197b88c53048240d48ca898e) · 1 commit

- [`crates/host/src/native/pointer.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/6f29e74c2544ba68197b88c53048240d48ca898e/crates/host/src/native/pointer.rs)
