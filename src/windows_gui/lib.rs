 

pub mod button {
    use crate::gui::Button;

    pub struct WinButton {

    }

    impl Button for WinButton {
        fn press(&self) {
            println!("pressing Mac button.");
        }
    }
}

pub mod checkbox {
    use crate::gui::Checkbox;

    pub struct WinCheckBox {

    }

    impl Checkbox for WinCheckBox {
        
        fn switch(&self) {
            println!("pressing Mac checkbox.");
        }
    }
}

pub mod factory {
    use crate::gui::GuiFactoryDynamic;
    use super::button::WinButton;
    use super::checkbox::WinCheckBox;

    pub struct WindowsFactory{

    }

    impl GuiFactoryDynamic for WindowsFactory {
        fn create_button(&self) -> Box<dyn crate::gui::Button> {
            return Box::new(WinButton{})
        }
    
        fn create_checkbox(&self) -> Box<dyn crate::gui::Checkbox> {
            return Box::new(WinCheckBox{})
        }
    }
}

 