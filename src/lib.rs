use rusty_logic::{prelude::*, resource_interface};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::prelude::*;

mod drawer;

pub mod prelude {
    use super::*;
    pub use wasm_bindgen::prelude::wasm_bindgen;
    /// Not using Nalgebra
    #[wasm_bindgen]
    pub struct JSV2(pub f32, pub f32);
    impl JSV2 {
        pub fn to_v2(&self) -> V2 {
            V2::new(self.0, self.1)
        }
    }
    impl From<V2> for JSV2 {
        fn from(value: V2) -> Self {
            Self(value.x, value.y)
        }
    }
    #[wasm_bindgen]
    pub struct JSColor3([u8; 3]);
    impl From<[u8; 3]> for JSColor3 {
        fn from(value: [u8; 3]) -> Self {
            Self(value)
        }
    }
    #[wasm_bindgen]
    pub struct JSColor4([u8; 4]);
    impl From<[u8; 4]> for JSColor4 {
        fn from(value: [u8; 4]) -> Self {
            Self(value)
        }
    }
    #[wasm_bindgen]
    pub struct JSGenericAlign2(GenericAlign2);
    impl From<GenericAlign2> for JSGenericAlign2 {
        fn from(value: GenericAlign2) -> Self {
            Self(value)
        }
    }
}

// A static container for your simulator instance
/*static CIRCUIT_SIMULATOR: Lazy<RefCell<Option<LogicCircuit>>> = Lazy::new(|| {
    RefCell::new(None)
});*/
thread_local! {
    static CIRCUIT_SIMULATOR: RefCell<Option<LogicCircuit>> = RefCell::new(None);
    static DRAW_DATA: RefCell<DrawData> = RefCell::new(DrawData::new(V2::zeros(), 20.0, IntV2(0, 0), FourWayDir::default(), Rc::new(Styles::default()), V2::zeros(), V2::zeros(), None));
}

#[wasm_bindgen]
pub fn wasm_init_toplevel_circuit(circuit_rel_path: String) -> Result<(), JsValue> {
    let circuit = resource_interface::load_circuit(&circuit_rel_path, false, true, IntV2(0, 0), FourWayDir::default(), "".to_owned())?;
    // Store the initialized circuit in the static variable
    CIRCUIT_SIMULATOR.with(|cell| {
        *cell.borrow_mut() = Some(circuit);
    });
    Ok(())
}

#[wasm_bindgen]
pub fn wasm_draw_circuit() {
     CIRCUIT_SIMULATOR.with(|cell| {
        if let Some(circuit) = &*cell.borrow() {
            DRAW_DATA.with(|cell| {
                circuit.draw(&(Box::new(drawer::JSDrawer::new(cell.borrow().clone())) as Box<dyn DrawInterface>));
            });
        }
    });
}