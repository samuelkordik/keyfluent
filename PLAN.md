# Keyfluent roadmap

**December 13, 2026 · P3a implemented · Mac checkpoint A next**
[Current build](STATUS.md) · [P3 implementation plan](docs/superpowers/plans/2026-12-13-p3-practice.md) · [Product design](docs/superpowers/specs/2026-11-25-keyfluent-design.md) · [Interface](DESIGN.md)

## Decisions and proposed sequence

Recorded by Codex (GPT-6.3-astra).

- Decision (Samuel, 2026-12-13) — Serve both Samuel and first-time tmux users. Start with a **polished personal alpha** before public release. The quality of the experience matters to whether practice becomes a habit.
- Decision (Samuel, 2026-12-13) — Accept any valid solution. **Shortcut mastery and shortcut best times require demonstrating the intended binding.**
- Decision (Samuel, 2026-12-13) — Build playable practice first. **Revisit the visual direction with Samuel after hands-on use** and before investing in presentation. Arcade is the starting point. Keep, refine or replace it based on that review.

Decision (Codex GPT-6.3-astra, not reviewed, 2026-12-13) — Split P3 into four milestones, allow 1–2 weeks for the trial and move essential progress and settings ahead of the rest of the curriculum. This gives real practice feedback time to influence later work. The first Mac build tests input, the second tests learning, and the polished alpha tests the habit. Keep these questions separate.

## Completed

| Phase | Evidence | Dashboard |
|---|---|---|
| [P0 Foundation](docs/superpowers/plans/2026-11-25-p0-foundation.md) | Workspace, container, CI, [Mac key probe](reference/mac-key-probe-2026-11-25.md) | kf-p0 |
| [UX exploration](docs/design/directions.md) | [Mockups](docs/design/mockups.html), design and tokens approved as the initial direction | kf-ux |
| [P1 Core and tmux](docs/superpowers/plans/2026-11-25-p1-core-tmux.md) | 17 Basics cards with canonical solutions tested against stock bindings | kf-p1 |
| [P2 Learning engine](docs/superpowers/plans/2026-11-26-p2-learning-engine.md) | Grading, FSRS, session planning, local storage and [end-to-end tests](crates/kf-tmux/tests/session.rs). P3 revises mastery credit. | kf-p2 |

## Next · P3 Basics alpha

One dashboard task, **kf-p3**, with four reviewable milestones. The first card is playable. Complete [Mac checkpoint A](MAC_AGENT.md) before starting P3b. Keep the existing subagent-driven execution method. Revise later tasks as Mac feedback arrives.

| Milestone | Deliverable | Exit check |
|---|---|---|
| P3a · First playable card | Storage repairs, real input, terminal, goal and key strip | On the Mac, complete and replay a side-by-side split. Check punctuation, pause and readability at 1000 × 700. |
| P3b · Full practice | All 17 cards, correction and delayed retry, binding credit, fair timing, saves | Complete a session on the Mac, restart and verify due counts. Try a valid alternative, a miss and a rename. |
| **Visual review** | Compare actual practice with the [original mockups](docs/design/mockups.html) | Samuel decides what to retain or change. Record rationale and update DESIGN.md, tokens and affected plans before polish. |
| P3c · Beginner experience | Today, quick/daily/free practice, first launch, pause, summary and basic controls | A beginner can start without docs, understand a miss, finish and return. Keyboard, zoom and reduced motion work. |
| P3d · Polished personal alpha | Apply the reviewed direction. Finish one light/dark pair, interaction details and optional sound. | Check every screen on Mac, including subsequent launch, mute and the no-work state. Samuel considers it ready for daily use. |

### Personal trial · 1–2 weeks after P3d

Use the polished alpha during normal work. Keep a short private note when something helps or gets in the way. No telemetry, streak or reminder feature. At the end, record concrete examples and a keep/change decision for each question.

1. Did Samuel return voluntarily, and did five cards feel like a satisfying stopping point?
2. Which shortcuts transferred to a real tmux session without looking them up?
3. Did grades and alternative-route feedback feel fair?
4. When did demonstrations or guided steps become repetitive?
5. Which visual effects or sounds still felt welcome after a week?

Fix habit, input, grading or data-loss problems before adding content. Use the findings to reprioritize the next milestones. Close kf-p3 after the trial review and disposition of blockers.

## After the trial

The letters are milestones within existing dashboard phases. **P5a depends on P4a, P4b follows P5a.** Before executing that interleave, align dashboard dependencies so neither parent waits for the other to close. Keep one task per phase. Write detailed plans against the code at each milestone.

| Order | Milestone | Exit check |
|---|---|---|
| 1 | P4a · Copy mode (kf-p4) | Learn vi copy mode first. Verify compact Mac keys, flag OS conflicts and test every canonical solution. Introduce deterministic fixture variations for familiar cards. |
| 2 | P5a · Essentials (kf-p5) | Configure daily cap, timing, speed, keys and appearance. Inspect per-binding progress, bests and next review. Verify settings survive restart. |
| 3 | P4b · Curriculum (kf-p4) | Add emacs copy mode, sessions, detach/fake shell, choose-tree, display-panes and layouts. Verify command behavior and every supported fixture variant. |
| 4 | P5b · Advanced tools (kf-p5) | Validate custom imports and changed-key resets, wild mode UI, OS flags, full theme/font choices, data controls, heatmap, history, calendar and forecast. |
| 5 | P6 · Scenarios (kf-p6) | Test multi-step goals and unlock only from demonstrated component mastery. |
| 6 | P7 · Public v0.1 (kf-p7) | UX and accessibility audit, fixes, icon and wordmark, credits, screenshots, tested macOS/Windows/Linux packages. |
| After P5b | Documentation site (kf-site) | Primary docs, theme credits, measured AA adjustments and instructions for original colors. |
| Later | Vim (kf-vim), Meta cards, FSRS optimization, possible terminal drill | Reassess after real tmux use. |

## Where decisions live

This roadmap owns sequence and status. The product spec owns learning rules. DESIGN.md owns presentation. The P3 plan consolidates outstanding P1/P2 work for the alpha. [Earlier engineering notes](docs/superpowers/notes/p1-followups.md) retain historical rationale and detailed P4/P5 simulator and import work. Completed implementation plans describe their original scope.
