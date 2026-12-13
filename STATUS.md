# Keyfluent status · December 13, 2026

**P0–P2 complete on main. P3a is next.** See the [implementation handoff](PROGRESS-NOTES.md). **No P3 code has landed.** The desktop window shows the name and version. The separate key probe works. Practice is playable only through automated simulations so far.

- The [Basics pack](crates/kf-tmux/cards/basics.toml) has 17 tested pane and window cards.
- The [session tests](crates/kf-tmux/tests/session.rs) exercise grading, scheduling, save/reload and summaries. They are the P2 baseline. P3 changes how alternative solutions affect shortcut credit.
- At code revision `c1c2632`, formatting, Clippy with warnings denied and all 211 workspace tests passed in the development container. The dependency audit was not rerun during the review.
- The [Mac probe](reference/mac-key-probe-2026-11-25.md) checked raw events on one keyboard layout. Playable practice still needs hands-on verification.

**Known limitations** include a schedule reset after repeated failures, repeated backups for malformed preferences, and personal bests awarded for some alternative routes. The [P3 plan](docs/superpowers/plans/2026-12-13-p3-practice.md) addresses them before the personal trial.

[Roadmap and review checkpoints](PLAN.md) · [Interface direction](DESIGN.md)
