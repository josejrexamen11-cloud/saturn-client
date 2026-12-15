use mod_api::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

#[derive(Default)]
struct Saturn {
    editor_open: Arc<AtomicBool>,
    editor_mapping: OnceLock<ModKeyMappingRef>,
}

#[mod_api::sunrise_mod]
impl Hooks for Saturn {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        registrar.register_key_mapping(
            KeyRegistration::new("hud_editor", "key.keyboard.right.shift")
                .label("key.saturn.hud_editor")
                .context(KeyConflictContext::InGame),
        );
    }

    fn client_setup(&self, host: &mut dyn ClientSetupContext, _: &mut ClientSetupEvent) {
        if let Ok(mapping) = host.mod_key_mapping("saturn_client", "hud_editor") {
            let _ = self.editor_mapping.set(mapping);
        }
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        if event.action != KeyAction::Press || !host.playing() {
            return;
        }
        let Some(mapping) = self.editor_mapping.get().copied() else {
            return;
        };
        let Ok((key, modifiers)) = mapping.binding(host) else {
            return;
        };
        if event.key == key && event.modifiers & 7 == modifiers.bits & 7 {
            self.editor_open.fetch_xor(true, Ordering::Relaxed);
        }
    }

    fn register_gui_layers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterGuiLayersEvent<'_>,
    ) {
        event.layers.register(
            "saturn:client_hud".into(),
            GuiLayerPlacement::Above("minecraft:hotbar".into()),
            Box::new({
                let editor_open = Arc::clone(&self.editor_open);
                move |host, draw| {
                    if host.hud_mode() != HudMode::AllVisible {
                        return;
                    }
                    let x = 8.0;
                    let y = 8.0;
                    draw.fill([x, y, 132.0, 36.0], 0xD9101722);
                    draw.fill([x, y, 2.0, 36.0], 0xFF39D5E8);
                    draw.text("SATURN", [x + 9.0, y + 7.0], 0xFFFFFFFF, true);
                    draw.text("CLIENT  /  26.3", [x + 9.0, y + 21.0], 0xFF9BB4C7, false);

                    if editor_open.load(Ordering::Relaxed) {
                        let ex = 8.0;
                        let ey = 52.0;
                        draw.fill([ex, ey, 190.0, 112.0], 0xE916202D);
                        draw.fill([ex, ey, 190.0, 2.0], 0xFF39D5E8);
                        draw.text("SATURN HUD EDITOR", [ex + 10.0, ey + 10.0], 0xFFFFFFFF, true);
                        draw.text("Editor enabled", [ex + 10.0, ey + 29.0], 0xFF39D5E8, false);
                        draw.text("Right Shift: close editor", [ex + 10.0, ey + 48.0], 0xFFD5E1EA, false);
                        draw.text("HUD layout controls are being built", [ex + 10.0, ey + 68.0], 0xFF9BB4C7, false);
                        draw.text("No game settings are changed", [ex + 10.0, ey + 86.0], 0xFF9BB4C7, false);
                    }
                }
            }),
        );
    }
}
