# Keyfluent

Keyfluent is an offline desktop shortcut trainer in development. Start with an intent like
“split this pane side by side” and practice the keys in a simulated tmux session. The goal is
to build fluency in a few minutes a day, with spaced repetition (FSRS) and local progress.

**Current build (P2).** The simulator, 17 Basics cards and learning engine run in tests.
The desktop app opens a placeholder window or a key probe. The playable practice interface
is [planned for P3](docs/superpowers/plans/2026-12-13-p3-practice.md).

**Planned release.** A polished personal alpha on macOS comes first, followed by broader
tmux lessons, custom bindings and public builds for macOS, Windows and Linux. Vim comes later.
No account, telemetry or network access.

[Status](STATUS.md) · [Roadmap](PLAN.md) · [Design](docs/superpowers/specs/2026-11-25-keyfluent-design.md)

## Build

Development builds and tests run in a Docker container (the dev machine is headless):

```sh
bin/dev cargo test
bin/dev cargo clippy --all-targets -- -D warnings
```

`bin/dev cargo run` has no display, so to see the app run it on a desktop with Rust installed:

```sh
cargo run -p kf-app                    # the app
cargo run -p kf-app -- --key-probe     # key probe: shows which keys reach the app
```

On macOS, `scripts/build-macos.sh` builds the app. It is unsigned, so on first launch
right-click the app and choose Open. See [`MAC_AGENT.md`](MAC_AGENT.md) for the Mac checks.

## License

MIT. See [`LICENSE`](LICENSE).
