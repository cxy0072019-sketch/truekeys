[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/vodka-safe-bindings) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...c165a9a23e5d98cd0971fefaa58aae573dc62376)

# 16 · Protect VODKA binding files after incomplete reads or failed writes

An incomplete read could be treated as an empty file. Validate the whole document, reject invalid or oversized data, stage an exclusive temporary file, verify the bytes and check the original again before replacing it. For a new file, refuse to overwrite a file that appeared in the meantime. This concerns the runtime file path. [Preset mode](host-preset-199.md) is a separate installer change.

## File and installer evidence

A separate Windows file probe called the production configuration code on disposable files. The baseline reduced a **1,048,602-byte** input to **41 bytes**. The candidate preserved the original byte for byte. Cases included invalid UTF-8, an embedded NUL, locks, temporary name collisions and denied renames. This probe predates the focused rerun below. No VODKA game process was launched for this check.

## Windows checks

**6 Rust tests passed.** See [test setup](../README.md#test-setup) for the Windows prerequisites.

From the repository root

```sh
cargo test --locked -p truekeys-controls vodka::tests -- --test-threads 1
```

<details>
<summary>Focused tests</summary>

- `vodka::tests::leave_space_for_the_restore_marker`
- `vodka::tests::no_lossy_rewrites_on_disable_or_restore`
- `vodka::tests::require_a_complete_read_before_replacing_bindings`
- `vodka::tests::the_last_enabled_counts`
- `vodka::tests::the_mode_goes_off_and_back`
- `vodka::tests::the_users_own_off_stays`

</details>

## Next checks

- [ ] Repeat create, disable and restore with a disposable VODKA profile and check the actual startup path.
- [ ] Review the remaining race between the final comparison and the OS move. Avoid claims about every possible concurrent writer.

## Integration notes

No change to the default `truekeys.ini`.

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`c165a9a`](https://github.com/cxy0072019-sketch/truekeys/commit/c165a9a23e5d98cd0971fefaa58aae573dc62376) · 1 commit

- [`crates/controls/src/vodka.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/c165a9a23e5d98cd0971fefaa58aae573dc62376/crates/controls/src/vodka.rs)
- [`crates/host/src/sys.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/c165a9a23e5d98cd0971fefaa58aae573dc62376/crates/host/src/sys.rs)
