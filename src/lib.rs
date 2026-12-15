use mod_api::*;

#[derive(Default)]
struct Saturn;

#[mod_api::sunrise_mod]
impl Hooks for Saturn {
    fn register_gui_layers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterGuiLayersEvent<'_>,
    ) {
        event.layers.register(
            "saturn:client_hud".into(),
            GuiLayerPlacement::Above("minecraft:hotbar".into()),
            Box::new(|host, draw| {
                if host.hud_mode() != HudMode::AllVisible {
                    return;
                }
                let x = 8.0;
                let y = 8.0;
                draw.fill([x, y, 112.0, 34.0], 0xD9101722);
                draw.fill([x, y, 2.0, 34.0], 0xFF39D5E8);
                draw.text("SATURN", [x + 9.0, y + 7.0], 0xFFFFFFFF, true);
                draw.text("CLIENT  /  26.3", [x + 9.0, y + 20.0], 0xFF9BB4C7, false);
            }),
        );
    }
}
