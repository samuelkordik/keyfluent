# Keyfluent status · December 13, 2026

**P3a is playable. [Mac checkpoint A](MAC_AGENT.md) is pending.** The app opens the
ungraded side-by-side split. Press Ctrl-B, release, then type %. Return replays a
successful split. Reset restores the fixture after a wrong turn. On Mac, Cmd-Shift-P
pauses and resumes. The separate key probe remains available.

[Start](crates/kf-app/tests/snapshots/initial.png) · [Prefix](crates/kf-app/tests/snapshots/prefix.png) · [Success](crates/kf-app/tests/snapshots/success.png)

## Verification

Codex (GPT-6.3-astra) verified code revision `758cf51` in the Linux development container.
Formatting, strict workspace Clippy, a locked desktop build and all 228 tests passed,
including the three 1000 × 700 images in one snapshot test. To reproduce the full suite
with the software renderer, run `bin/dev env XDG_RUNTIME_DIR=/tmp cargo test --workspace -- --include-ignored`.
The default run skips the renderer comparison and still exercises keyboard replay.

The storage tests cover eight consecutive Again grades, one-time preference repair,
overlapping launches and interrupted saves. Windows rename errors were injected on Linux.
Offline dependency bans, sources and licenses passed with a missing license metadata
warning for rs-fsrs. The advisory database was unavailable offline.

## Before P3b

- Check the physical keyboard, pause, replay and readability on Mac. The [earlier probe](reference/mac-key-probe-2026-11-25.md) supplied test events. A real bare F5 immediately after a Ctrl tap can be mistaken for the Mission Control artifact.
- The prototype uses the dark palette and egui fonts. It holds a writer lock and cleans stale snapshots. It does not load a daily queue, grade or save attempts.
- All 17 [Basics cards](crates/kf-tmux/cards/basics.toml) have simulator tests. P3b will connect the learning loop and correct alternative-route mastery and best times. Keep kf-p3 open through the personal trial.

[Roadmap](PLAN.md) · [Practice plan](docs/superpowers/plans/2026-12-13-p3-practice.md) · [Interface](DESIGN.md)
