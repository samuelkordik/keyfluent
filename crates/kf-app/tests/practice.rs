use eframe::egui::{os::OperatingSystem, vec2, Event, Key, Modifiers};
use egui_kittest::{kittest::Queryable, Harness};
use kf_app::KeyfluentApp;

fn press(h: &mut Harness<KeyfluentApp>, key: Key, modifiers: Modifiers, text: Option<&str>) {
    for pressed in [true, false] {
        h.event(Event::Key {
            key,
            physical_key: Some(key),
            modifiers,
            pressed,
            repeat: false,
        });
        if pressed {
            if let Some(s) = text {
                h.event(Event::Text(s.into()));
            }
        }
    }
    h.run_steps(2);
}

#[test]
fn split_h_replay() {
    replay(|_, _| {});
}

fn practice() -> Harness<'static, KeyfluentApp> {
    Harness::builder()
        .with_render_cursor(false)
        .with_step_dt(0.025)
        .with_size(vec2(1000., 700.))
        .with_os(OperatingSystem::Mac)
        .build_eframe(|_| KeyfluentApp::default())
}

fn replay(mut snapshot: impl FnMut(&mut Harness<KeyfluentApp>, &str)) {
    let mut h = practice();
    let pause = Modifiers::MAC_CMD | Modifiers::COMMAND | Modifiers::SHIFT;
    h.get_by_label_contains("Terminal: 1 pane");
    snapshot(&mut h, "initial");
    for pass in 0..2 {
        press(&mut h, Key::B, Modifiers::CTRL, None);
        h.get_by_label("Prefix on");
        if pass == 0 {
            snapshot(&mut h, "prefix");
        }
        press(&mut h, Key::P, pause, None);
        h.get_by_label("Resume");
        press(&mut h, Key::Num5, Modifiers::SHIFT, Some("%"));
        h.get_by_label_contains("Terminal: 1 pane");
        press(&mut h, Key::P, pause, None);
        h.get_by_label("Prefix on");
        press(&mut h, Key::Num5, Modifiers::SHIFT, Some("%"));
        h.get_by_label_contains("Terminal: 2 panes");
        h.get_by_label_contains("Enter to replay");
        if pass == 0 {
            snapshot(&mut h, "success");
        }
        press(&mut h, Key::Enter, Modifiers::NONE, None);
        h.get_by_label_contains("Terminal: 1 pane");
    }
}

#[test]
fn reset_and_resume_do_not_capture_simulator_keys() {
    let mut h = practice();
    press(&mut h, Key::B, Modifiers::CTRL, None);
    press(&mut h, Key::X, Modifiers::NONE, Some("x"));
    press(&mut h, Key::Y, Modifiers::NONE, Some("y"));
    h.get_by_label_contains("Terminal: detached");
    h.get_by_label("Reset").click();
    h.run_steps(2);
    h.get_by_label_contains("Terminal: 1 pane");
    for action in ["Pause", "Resume"] {
        h.get_by_label(action).click();
        h.run_steps(2);
    }
    press(&mut h, Key::B, Modifiers::CTRL, None);
    press(&mut h, Key::Space, Modifiers::NONE, Some(" "));
    h.get_by_label("Space");
    h.get_by_label("Pause");
    press(&mut h, Key::B, Modifiers::CTRL, None);
    press(&mut h, Key::ArrowLeft, Modifiers::NONE, None);
    h.get_by_label("Repeat");
    h.run_steps(24);
    assert!(h.query_by_label("Repeat").is_none());
}

#[test]
fn whats_new_opens_without_sending_keys_to_the_drill() {
    let mut h = practice();
    h.run_steps(2);
    let link = format!("What’s New v{}", env!("CARGO_PKG_VERSION"));
    h.get_by_label(&link).click();
    h.run_steps(3);
    h.get_by_label_contains("You have version");
    press(&mut h, Key::B, Modifiers::CTRL, None);
    assert!(h.query_by_label("Prefix on").is_none());
    press(&mut h, Key::Escape, Modifiers::NONE, None);
    assert!(h.query_by_label_contains("You have version").is_none());
    press(&mut h, Key::B, Modifiers::CTRL, None);
    h.get_by_label("Prefix on");
}

#[test]
#[ignore = "compare PNGs on the Linux software renderer in bin/dev"]
#[allow(clippy::unwrap_used)]
fn practice_snapshots() {
    replay(|h, name| {
        let image = h.render().unwrap();
        assert_eq!(image.dimensions(), (1000, 700));
        if name == "success" {
            // At 1000 x 700 the split bisects the terminal from the top to the status row.
            let divider = (395..408).any(|x| (106..568).all(|y| image.get_pixel(x, y).0[1] > 100));
            assert!(divider, "missing or discontinuous split border");
        }
        let path = format!("tests/snapshots/{name}.png");
        if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
            image.save(&path).unwrap();
        }
        let expected = image::open(&path).unwrap().to_rgba8();
        assert!(image == expected, "practice snapshot differs: {path}");
    });
}
