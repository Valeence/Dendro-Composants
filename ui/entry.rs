use super::{extensions::{Renderer, Slot}, *};

// The inventory also uses the shared 3D assembly when My PC is absent.
pub static DRIVERS: Renderer = Renderer {
    mesh: Some(crate::chassis::MODEL),
    ..Renderer::new(Slot::Drivers, |ui, app, _| match app.prompt {
        Some(Prompt::Drivers(which)) => ui.confirm_drivers(app, which),
        Some(Prompt::Bios(step)) => ui.confirm_bios(app, step),
        _ if app.drivers.visible => ui.pilots(app),
        _ => ui.hardware(app),
    })
};
