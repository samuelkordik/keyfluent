//! Translate egui events into practice actions.

use eframe::egui::{Event, Key as K, KeyboardShortcut, Modifiers};
use kf_core::key::{Key, KeyBase, NamedKey as N};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Key(Key),
    Pause,
}

/// The Mac probe recorded a bare F5 after Mission Control intercepted Ctrl-Up.
#[derive(Default)]
enum CtrlTap {
    #[default]
    Idle,
    Pressed(K),
    Released,
}

pub struct Input {
    mac: bool,
    pause: KeyboardShortcut,
    option_as_meta: bool,
    ctrl: CtrlTap,
    suppress_text: bool,
}

impl Input {
    /// Cmd-Shift-P on Mac, Ctrl-Shift-P elsewhere, with Option as Meta.
    pub fn defaults(mac: bool) -> Self {
        Self::new(mac, Self::default_pause(), true)
    }

    pub fn default_pause() -> KeyboardShortcut {
        KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, K::P)
    }

    pub fn new(mac: bool, mut pause: KeyboardShortcut, option_as_meta: bool) -> Self {
        pause.modifiers = explicit(pause.modifiers, mac);
        Self {
            mac,
            pause,
            option_as_meta,
            ctrl: CtrlTap::Idle,
            suppress_text: false,
        }
    }

    /// Feed raw events in order, including key releases and focus changes.
    pub fn feed(&mut self, event: &Event) -> Option<Action> {
        let Event::Key {
            key,
            physical_key,
            pressed,
            repeat,
            modifiers,
        } = *event
        else {
            match event {
                Event::WindowFocused(_) => {
                    self.ctrl = CtrlTap::Idle;
                    self.suppress_text = false;
                }
                Event::Text(text) => {
                    self.ctrl = CtrlTap::Idle;
                    if !std::mem::take(&mut self.suppress_text) {
                        let c = single_char(text)?;
                        if !c.is_control() {
                            return Key::from_char(c).map(Action::Key);
                        }
                    }
                }
                _ => {}
            }
            return None;
        };

        // A key event supersedes any missing Text (e.g. Ctrl-b on macOS).
        self.suppress_text = false;
        let mods = explicit(modifiers, self.mac);
        let previous = std::mem::take(&mut self.ctrl);
        if self.mac && matches!(key, K::ControlLeft | K::ControlRight) {
            self.ctrl = match (pressed, previous) {
                (true, _) if mods.is_none() => CtrlTap::Pressed(key),
                (false, CtrlTap::Pressed(k)) if k == key => CtrlTap::Released,
                _ => CtrlTap::Idle,
            };
            return None;
        }
        if !pressed || (matches!(previous, CtrlTap::Released) && key == K::F5 && mods.is_none()) {
            return None;
        }

        if self.pause.logical_key == key && self.pause.modifiers == mods {
            self.suppress_text = true;
            return (!repeat).then_some(Action::Pause);
        }
        if mods.mac_cmd {
            self.suppress_text = true;
            return None;
        }

        let meta = mods.alt && (!self.mac || self.option_as_meta);
        let source = if meta {
            physical_key.unwrap_or(key)
        } else {
            key
        };
        let base = if let Some(named) = named(source) {
            KeyBase::Named(named)
        } else if mods.ctrl || meta {
            let c = match source {
                K::Space => ' ',
                K::Minus => '-',
                K::Quote => '\'',
                _ => single_char(source.symbol_or_name())?.to_ascii_lowercase(),
            };
            self.suppress_text = true;
            KeyBase::Char(c)
        } else {
            return None; // Wait for layout-aware Text, including Space.
        };
        Some(Action::Key(
            Key {
                base,
                ctrl: mods.ctrl,
                meta,
                shift: mods.shift,
            }
            .normalized(),
        ))
    }
}

// egui's command flag mirrors the platform shortcut modifier on real keyboards.
fn explicit(mut mods: Modifiers, mac: bool) -> Modifiers {
    if mods.command {
        if mac {
            mods.mac_cmd = true;
        } else {
            mods.ctrl = true;
        }
        mods.command = false;
    }
    mods
}

fn single_char(s: &str) -> Option<char> {
    let mut chars = s.chars();
    let c = chars.next()?;
    chars.next().is_none().then_some(c)
}

fn named(key: K) -> Option<N> {
    Some(match key {
        K::ArrowUp => N::Up,
        K::ArrowDown => N::Down,
        K::ArrowLeft => N::Left,
        K::ArrowRight => N::Right,
        K::PageUp => N::PPage,
        K::PageDown => N::NPage,
        K::Home => N::Home,
        K::End => N::End,
        K::Enter => N::Enter,
        K::Escape => N::Escape,
        K::Tab => N::Tab,
        K::Backspace => N::BSpace,
        K::Insert => N::IC,
        K::Delete => N::DC,
        K::F1 => N::F(1),
        K::F2 => N::F(2),
        K::F3 => N::F(3),
        K::F4 => N::F(4),
        K::F5 => N::F(5),
        K::F6 => N::F(6),
        K::F7 => N::F(7),
        K::F8 => N::F(8),
        K::F9 => N::F(9),
        K::F10 => N::F(10),
        K::F11 => N::F(11),
        K::F12 => N::F(12),
        _ => return None,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use Modifiers as M;

    fn press(key: K, modifiers: M) -> Event {
        Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    fn text(s: &str) -> Event {
        Event::Text(s.into())
    }

    fn key(s: &str) -> Action {
        Action::Key(s.parse().unwrap())
    }

    fn replay(mut input: Input, events: &[Event]) -> Vec<Action> {
        events
            .iter()
            .filter_map(|event| input.feed(event))
            .collect()
    }

    #[test]
    fn mac_probe_delivers_one_action_per_press() {
        let events = [
            press(K::ControlLeft, M::NONE),
            press(K::B, M::CTRL),
            press(K::Num5, M::SHIFT),
            text("%"),
            press(K::Quote, M::SHIFT),
            text("\""),
            press(K::Space, M::NONE),
            text(" "),
            press(K::ArrowUp, M::SHIFT),
            press(K::Escape, M::NONE),
            press(K::Enter, M::NONE),
            press(K::Num1, M::ALT),
            text("¡"),
            press(K::ShiftLeft, M::CTRL),
            press(K::F13, M::NONE),
        ];
        assert_eq!(
            replay(Input::defaults(true), &events),
            ["C-b", "%", "\"", "Space", "S-Up", "Escape", "Enter", "M-1"].map(key)
        );
    }

    #[test]
    fn option_uses_physical_key_or_layout_text() {
        let events = [
            Event::Key {
                key: K::Q,
                physical_key: Some(K::A),
                pressed: true,
                repeat: false,
                modifiers: M::ALT,
            },
            text("å"),
        ];
        assert_eq!(replay(Input::defaults(true), &events), [key("M-a")]);
        let input = Input::new(true, KeyboardShortcut::new(M::NONE, K::F1), false);
        assert_eq!(replay(input, &events), [key("å")]);
    }

    #[test]
    fn suppression_ends_with_pair_next_key_or_focus_change() {
        let events = [
            press(K::B, M::CTRL),
            text("b"),
            text("é"),
            press(K::B, M::CTRL),
            press(K::A, M::NONE),
            text("a"),
            press(K::Num1, M::ALT),
            Event::WindowFocused(false),
            Event::WindowFocused(true),
            text("ß"),
        ];
        assert_eq!(
            replay(Input::defaults(true), &events),
            ["C-b", "é", "C-b", "a", "M-1", "ß"].map(key)
        );
    }

    #[test]
    fn only_mac_ctrl_tap_filters_the_next_bare_f5() {
        let ctrl = press(K::ControlRight, M::NONE);
        let release = Event::Key {
            key: K::ControlRight,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: M::CTRL,
        };
        let f5 = press(K::F5, M::NONE);
        let events = [
            ctrl.clone(),
            release.clone(),
            f5.clone(),
            f5.clone(),
            ctrl,
            press(K::B, M::CTRL),
            release,
            f5,
        ];
        assert_eq!(
            replay(Input::defaults(true), &events),
            ["F5", "C-b", "F5"].map(key)
        );
        assert_eq!(
            replay(Input::defaults(false), &events),
            ["F5", "F5", "C-b", "F5"].map(key)
        );
    }

    #[test]
    fn pause_checks_exact_modifiers_and_ignores_repeat_and_other_cmd_chords() {
        let cmd = M::MAC_CMD | M::COMMAND;
        let ctrl = M::CTRL | M::COMMAND;
        let events = [
            press(K::P, cmd | M::SHIFT),
            Event::Key {
                key: K::P,
                physical_key: None,
                pressed: true,
                repeat: true,
                modifiers: cmd | M::SHIFT,
            },
            press(K::P, cmd),
            text("p"),
            press(K::P, M::CTRL | M::SHIFT),
            press(K::P, M::CTRL | M::SHIFT | M::ALT),
        ];
        assert_eq!(
            replay(Input::defaults(true), &events),
            [Action::Pause, key("C-p"), key("M-C-p")]
        );
        let events = [
            press(K::P, ctrl | M::SHIFT),
            press(K::B, ctrl),
            press(K::PageUp, M::NONE),
        ];
        assert_eq!(
            replay(Input::defaults(false), &events),
            [Action::Pause, key("C-b"), key("PPage")]
        );
        let custom = Input::new(false, KeyboardShortcut::new(M::CTRL, K::B), true);
        assert_eq!(
            replay(custom, &events),
            [key("C-p"), Action::Pause, key("PPage")]
        );
    }
}
