[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/host-preset-199) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...24c8c7dd11206e51680a0a0536d58d88454bd249) · [#199](https://github.com/FiveNine/truekeys/issues/199)

# 11 · Preserve VODKA mode when loading a key preset

Applying a preset from a different host could silently change the installed `vodka` setting. Keep the current mode when planning immediate or deferred edits. Explicit backup restore still uses the saved document. Honor a leading byte-order mark and the last valid setting. This addresses one configuration risk associated with the issue.

## File and installer evidence

The installer test failed on the old code when an installation with `vodka = on` loaded the default preset. The new tests cover the opposite direction, repeated apply, literal restore and pending native changes. No VODKA gameplay was involved. This does not explain every report of E or right-click failing.

## Windows checks

**63 installer tests passed.** See [test setup](../README.md#test-setup) for the Windows prerequisites.

From `installer/` with its matching DLL beside the test executable

```sh
cargo test --locked -- --test-threads 1
```

## Next checks

- [ ] Apply two presets on a VODKA installation, exit and reopen. Check the saved mode and actual interactions.
- [ ] Repeat on a different host and compare with an explicit restore.

## Integration notes

No change to the default `truekeys.ini`.

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`24c8c7d`](https://github.com/cxy0072019-sketch/truekeys/commit/24c8c7dd11206e51680a0a0536d58d88454bd249) · 1 commit

- [`installer/src/app/engine.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/24c8c7dd11206e51680a0a0536d58d88454bd249/installer/src/app/engine.rs)
- [`installer/src/ui/mod.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/24c8c7dd11206e51680a0a0536d58d88454bd249/installer/src/ui/mod.rs)
- [`installer/src/vodka.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/24c8c7dd11206e51680a0a0536d58d88454bd249/installer/src/vodka.rs)
