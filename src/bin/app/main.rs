mod render;

use render::render;
use design_pattern::gui::lib::GuiFactoryDynamic;
use design_pattern::macos_gui::lib::MacFactory;
use design_pattern::windows_gui::lib::WindowsFactory;

fn main() {
    let windows = true;

    if windows {
        render(WindowsFactory);
    } else {
        render(MacFactory);
    }
}