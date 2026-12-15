use mod_api::{self, GuiLayerPlacement, Hooks, RegisterGuiLayersEvent, RegistrationContext};

/// SATURN's first client HUD layer.
///
/// This intentionally starts with a small, safe render-only surface. The
/// feature modules are being added incrementally against the pinned Sunrise SDK.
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
            "saturn:client_branding".into(),
            GuiLayerPlacement::Above("minecraft:hotbar".into()),
            Box::new(|_host, draw| {
                let left = 8.0;
                let top = 8.0;

                // Compact dark panel with a subtle cyan accent.
                draw.fill([left, top, 92.0, 30.0], 0xC9101722);
                draw.fill([left, top, 2.0, 30.0], 0xFF39D5E8);
                draw.text_scaled("SATURN", [left + 8.0, top + 6.0], 1.0, 0xFFFFFFFF, true);
                draw.text_scaled("CLIENT  •  26.3", [left + 8.0, top + 18.0], 0.65, 0xFF9BB4C7, false);
            }),
        );
    }
}
