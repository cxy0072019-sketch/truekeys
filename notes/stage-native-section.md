[← Test queue](../README.md) · [Branch](https://github.com/cxy0072019-sketch/truekeys/tree/fix/stage-native-section) · [Full diff](https://github.com/cxy0072019-sketch/truekeys/compare/4393c80e61ec52fd7d9274233110d6dc6c7fcabd...82e75b118945350ee9cd14a003ffd122ceec3ed7)

# 12 · Defer native keys when either preset omits the section

The preset planner previously returned the entire target if either document lacked `[native]`. That could change live native keys. Stage the addition or removal until the game exits and apply ordinary edits through the existing document editor. Keep the full target for later. Avoid splitting a non-ASCII token while parsing the action prefix.

## File and installer evidence

A Windows fixture reproduced the original premature change. The branch covers missing and repeated sections, an empty header at end of file, Windows line endings, a byte-order mark, non-ASCII tokens and a closed-game swap. These were document-level checks.

## Windows checks

**63 installer tests passed.** See [test setup](../README.md#test-setup) for the Windows prerequisites.

From `installer/` with its matching DLL beside the test executable

```sh
cargo test --locked -- --test-threads 1
```

## Next checks

- [ ] Check the preview in the installer using disposable copies of both presets and confirm the deferred result after normal exit.
- [ ] Do not edit native bindings manually while the game is running.

## Integration notes

No change to the default `truekeys.ini`.

Base [`4393c80`](https://github.com/FiveNine/truekeys/commit/4393c80e61ec52fd7d9274233110d6dc6c7fcabd) · Tip [`82e75b1`](https://github.com/cxy0072019-sketch/truekeys/commit/82e75b118945350ee9cd14a003ffd122ceec3ed7) · 1 commit

- [`installer/src/editor/swap.rs`](https://github.com/cxy0072019-sketch/truekeys/blob/82e75b118945350ee9cd14a003ffd122ceec3ed7/installer/src/editor/swap.rs)
