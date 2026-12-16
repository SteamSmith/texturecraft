//! Shader Settings shows each of its settings once: the height strength lives in the texture set settings

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use texturecraft_ui_egui::TextureCraftApp;
use texturecraft_ui_egui::docking::Panel;

const WINDOW_SIZE: egui::Vec2 = egui::vec2(1600.0, 960.0);

/// Small texture and bake sizes keep the sample session fast; the panel doesn't depend on them
const TEXTURE_RESOLUTION: u32 = 256;
const BAKE_RESOLUTION: u32 = 64;

/// Frames for the first layout and fonts to settle
const STARTUP_FRAMES: usize = 4;

#[test]
fn shader_settings_leave_the_height_strength_to_the_texture_set_settings() {
    let session = texturecraft_engine::sample_session(TEXTURE_RESOLUTION, BAKE_RESOLUTION).unwrap();
    let mut harness = Harness::builder()
        .with_size(WINDOW_SIZE)
        .with_context_setup(texturecraft_ui_egui::framework::install_headless)
        .build_eframe(|cc| TextureCraftApp::new(cc, session));

    // The labels below are English; a first run would speak the system's language
    harness.state_mut().ui.prefs.language = "en".into();
    harness.state_mut().ui.dock.focus(Panel::Shader);
    harness.run_steps(STARTUP_FRAMES);

    assert!(harness.query_by_label("AO Intensity").is_some(), "the Shader Settings panel is shown");

    // Only Shader Settings can show the slider while Texture Set Settings is hidden
    assert!(!harness.state().ui.dock.is_visible(Panel::TextureSetSettings), "Texture Set Settings is behind Layers");
    assert!(harness.query_by_label("Height to normal strength").is_none());
}

/// A window tall enough to show the whole panel, so every button is on screen to click
const TALL_WINDOW_SIZE: egui::Vec2 = egui::vec2(1600.0, 2600.0);

fn shader_panel() -> Harness<'static, TextureCraftApp> {
    let session = texturecraft_engine::sample_session(TEXTURE_RESOLUTION, BAKE_RESOLUTION).unwrap();
    let mut harness = Harness::builder()
        .with_size(TALL_WINDOW_SIZE)
        .with_context_setup(texturecraft_ui_egui::framework::install_headless)
        .build_eframe(|cc| TextureCraftApp::new(cc, session));
    harness.state_mut().ui.prefs.language = "en".into();
    harness.state_mut().ui.dock.focus(Panel::Shader);
    harness.run_steps(STARTUP_FRAMES);
    harness
}

/// Whether a combo box shows `text`
fn mode(harness: &Harness<'_, TextureCraftApp>, text: &str) -> bool {
    harness.get_all_by_role(egui::Role::ComboBox).any(|combo| combo.accesskit_node().value().as_deref() == Some(text))
}

#[test]
fn the_subdivision_count_is_set_in_uniform_mode_and_restore_defaults_puts_automatic_back() {
    let mut harness = shader_panel();
    assert_eq!(harness.state().session.doc.project.display.subdivision, None, "projects start Automatic");

    harness.state_mut().session.doc.project.display.subdivision = Some(3);
    harness.run_steps(STARTUP_FRAMES);
    assert!(mode(&harness, "Uniform"), "the mode shows Uniform once a count is set");
    assert!(harness.query_by_label("Subdivision Count").is_some());

    // The panel scrolls: the displacement section's button is the last one
    harness.get_all_by_label("Restore defaults").last().unwrap().scroll_to_me();
    harness.run_steps(STARTUP_FRAMES);
    harness.get_all_by_label("Restore defaults").last().unwrap().click();
    harness.run_steps(STARTUP_FRAMES);
    assert_eq!(harness.state().session.doc.project.display.subdivision, None);
    assert!(mode(&harness, "Automatic"));
}

#[test]
fn the_panel_says_when_the_triangle_limit_cuts_the_count_back() {
    let mut harness = shader_panel();
    let triangles = harness.state().session.mesh.triangle_count();
    harness.state_mut().session.doc.project.display.subdivision = Some(6);
    harness.run_steps(STARTUP_FRAMES);
    let limited = texturecraft_render::level_for_request(triangles, Some(6)).1;
    assert!(limited, "the sample mesh has {triangles} triangles: too many for count 6");
    assert!(harness.query_all_by_label_contains("Limited to").next().is_some(), "the panel names the limit");

    harness.state_mut().session.doc.project.display.subdivision = Some(0);
    harness.run_steps(STARTUP_FRAMES);
    assert!(harness.query_all_by_label_contains("Limited to").next().is_none(), "no note while the count is within the limit");
}
