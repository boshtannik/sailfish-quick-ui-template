mod platform;

use std::{cell::RefCell, rc::Rc};

slint::include_modules!();

include!(concat!(env!("OUT_DIR"), "/quick_ui_model.rs"));

const INK: (u8, u8, u8) = (0, 0, 0);
const PAPER: (u8, u8, u8) = (255, 255, 255);
const PERCENT_MAX: f32 = 100.0;

fn rgb((red, green, blue): (u8, u8, u8)) -> slint::Color {
    slint::Color::from_rgb_u8(red, green, blue)
}

fn apply_theme(ui: &QuickUiWindow, inverted: bool) {
    let (background, foreground) = if inverted { (PAPER, INK) } else { (INK, PAPER) };
    let (selected_background, selected_foreground) = (foreground, background);
    ui.set_theme_background(rgb(background));
    ui.set_theme_foreground(rgb(foreground));
    ui.set_theme_selected_background(rgb(selected_background));
    ui.set_theme_selected_foreground(rgb(selected_foreground));
}

fn map_sound(sound: QuickUiSound) -> quick_ui_backend::Sound {
    match sound {
        QuickUiSound::Select => quick_ui_backend::Sound::Select,
        QuickUiSound::Good => quick_ui_backend::Sound::GoodAction,
        QuickUiSound::Bad => quick_ui_backend::Sound::BadAction,
        QuickUiSound::Error => quick_ui_backend::Sound::Error,
    }
}

fn map_vibration_strength(strength: VibroStrength) -> quick_ui_backend::VibrationStrength {
    match strength {
        VibroStrength::Weak => quick_ui_backend::VibrationStrength::Weak,
        VibroStrength::Normal => quick_ui_backend::VibrationStrength::Normal,
        VibroStrength::Strong => quick_ui_backend::VibrationStrength::Strong,
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let options = platform::options();
    quick_ui_backend::install(options)?;

    let ui = QuickUiWindow::new()?;
    install_quick_ui_hooks(&ui);
    apply_theme(&ui, false);
    ui.set_features_0_checked(options.sound.enabled);
    ui.set_features_1_checked(options.vibration.enabled);
    ui.set_master_volume_value(options.sound.volume * PERCENT_MAX);
    ui.set_vibro_strength_value(
        match options.vibration.strength {
            quick_ui_backend::VibrationStrength::Weak => VibroStrength::Weak,
            quick_ui_backend::VibrationStrength::Normal => VibroStrength::Normal,
            quick_ui_backend::VibrationStrength::Strong => VibroStrength::Strong,
        }
        .as_value(),
    );

    ui.on_play_sound(|sound| {
        quick_ui_backend::play_sound(map_sound(sound));
        quick_ui_backend::vibrate();
    });
    ui.on_master_volume_changed(|value| {
        quick_ui_backend::set_sound_volume(value / PERCENT_MAX);
    });
    ui.on_features_changed({
        let ui_weak = ui.as_weak();
        move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let features = Features::from_flags([
                ui.get_features_0_checked(),
                ui.get_features_1_checked(),
            ]);
            quick_ui_backend::set_sound_enabled(features.sound_effects);
            quick_ui_backend::set_vibration_enabled(features.vibration);
        }
    });
    ui.on_vibro_strength_changed(|value| {
        if let Some(strength) = VibroStrength::from_value(value) {
            quick_ui_backend::set_vibration_strength(map_vibration_strength(strength));
        }
    });
    let history = Rc::new(RefCell::new(Vec::<String>::new()));
    ui.on_menu_requested({
        let ui_weak = ui.as_weak();
        let history = history.clone();
        move |target| {
            let Some(ui) = ui_weak.upgrade() else { return };
            let current = ui.get_active_menu().to_string();
            if target.as_str() == current || target.is_empty() {
                return;
            }
            history.borrow_mut().push(current);
            ui.set_active_menu(target);
            ui.set_can_go_back(true);
        }
    });
    ui.on_cancelled({
        let ui_weak = ui.as_weak();
        move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let previous = history.borrow_mut().pop();
            if let Some(previous) = previous {
                ui.set_active_menu(previous.into());
                ui.set_can_go_back(!history.borrow().is_empty());
            }
        }
    });
    ui.on_invert_toggled({
        let ui_weak = ui.as_weak();
        move |checked| {
            if let Some(ui) = ui_weak.upgrade() {
                apply_theme(&ui, checked);
            }
        }
    });
    ui.on_quit_triggered(|| {
        if let Err(error) = slint::quit_event_loop() {
            eprintln!("quit event loop: {error}");
        }
    });
    ui.run()
}
