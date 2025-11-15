 

pub mod button {
    use crate::gui::Button;

    pub struct MacButton {

    }

    impl Button for MacButton {
        fn press(&self) {
            println!("pressing Mac button.");
        }
    }
}

pub mod checkbox {
    use crate::gui::Checkbox;

    pub struct MacCheckBox {

    }

    impl Checkbox for MacCheckBox {
        
        fn switch(&self) {
            println!("pressing Mac checkbox.");
        }
    }
}

pub mod factory {
    use crate::gui::GuiFactoryDynamic;
    use super::button::MacButton;
    use super::checkbox::MacCheckBox;

    pub struct MacFactory{

    }

    impl GuiFactoryDynamic for MacFactory {
        fn create_button(&self) -> Box<dyn crate::gui::Button> {
            return Box::new(MacButton{})
        }
    
        fn create_checkbox(&self) -> Box<dyn crate::gui::Checkbox> {
            return Box::new(MacCheckBox{})
        }
    }
}

 