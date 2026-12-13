# Keyfluent

Keyfluent is an offline desktop shortcut trainer in development. Start with an intent like
“split this pane side by side” and practice the keys in a simulated tmux session. The goal is
to build fluency in a few minutes a day, with spaced repetition (FSRS) and local progress.

**Current build (P3a).** The app opens one ungraded tmux drill. Press **Ctrl-B**,
release both keys, then type **%** to split the pane side by side. Press **Return**
to replay or click **Reset** to start over. Pause and resume with **Cmd-Shift-P**
on Mac or **Ctrl-Shift-P** elsewhere. This drill leaves progress and review history
unchanged. The full 17-card learning loop is planned for P3b.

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
