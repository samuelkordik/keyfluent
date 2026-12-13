use kf_app::probe::ProbeApp;
use kf_app::{KeyfluentApp, APP_NAME, MIN_WINDOW_SIZE};
use kf_core::store::Store;

struct StartupError(String);

impl eframe::App for StartupError {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        ui.heading("Couldn’t start Keyfluent");
        ui.label(&self.0);
        if ui.button("Close").clicked() {
            ui.ctx()
                .send_viewport_cmd(eframe::egui::ViewportCommand::Close);
        }
    }
}

#[test]
fn second_launch_explains_how_to_continue() {
    use egui_kittest::{kittest::Queryable, Harness};
    let h = Harness::builder()
        .with_size(eframe::egui::vec2(420.0, 160.0))
        .build_eframe(|_| StartupError(kf_core::store::StoreError::AlreadyOpen.to_string()));
    h.get_by_label_contains("Switch to the open window");
    h.get_by_label("Close");
}

fn main() -> eframe::Result {
    let key_probe = std::env::args().any(|a| a == "--key-probe");
    // Keep the guard alive until run_native returns, including app shutdown.
    let _writer = if key_probe {
        None
    } else {
        match Store::default_location()
            .ok_or_else(|| "Couldn’t locate your application data folder.".to_owned())
            .and_then(|store| store.try_lock().map_err(|err| err.to_string()))
        {
            Ok(guard) => Some(guard),
            Err(message) => {
                eprintln!("{message}");
                return eframe::run_native(
                    APP_NAME,
                    eframe::NativeOptions {
                        viewport: eframe::egui::ViewportBuilder::default()
                            .with_inner_size([420.0, 160.0]),
                        ..Default::default()
                    },
                    Box::new(move |_| Ok(Box::new(StartupError(message)))),
                );
            }
        }
    };
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_inner_size(MIN_WINDOW_SIZE)
            .with_min_inner_size(MIN_WINDOW_SIZE),
        ..Default::default()
    };
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| {
            if key_probe {
                Ok(Box::new(ProbeApp::new(&cc.egui_ctx)))
            } else {
                Ok(Box::<KeyfluentApp>::default())
            }
        }),
    )
}
