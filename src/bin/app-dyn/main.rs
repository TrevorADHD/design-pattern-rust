mod render;

use render::render;

use design_pattern::gui::lib::GuiFactoryDynamic;
use design_pattern::macos_gui::lib::factory::MacFactory;
use design_pattern::windows_gui::lib::factory::WindowsFactory;

fn main() {
    let windows = false;

    // Allocate a factory object in runtime depending on unpredictable input.
    let factory: &dyn GuiFactoryDynamic = if windows {
        &WindowsFactory{}
    } else {
        &MacFactory{}
    };

    // Factory invocation can be inlined right here.
    let button = factory.create_button();
    button.press();

    // Factory object can be passed to a function as a parameter.
    render(factory);
}
 