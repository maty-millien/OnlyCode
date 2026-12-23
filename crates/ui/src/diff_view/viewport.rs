use std::{cell::Cell, rc::Rc};

use gpui::{Bounds, IntoElement, Pixels, Styled, canvas};

#[derive(Default)]
pub struct Viewport {
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl Viewport {
    pub fn measure(&self) -> impl IntoElement + use<> {
        let shown = self.bounds.clone();
        let measure = canvas(
            move |bounds, window, _| {
                if shown.replace(bounds).size != bounds.size {
                    window.on_next_frame(|window, _| window.refresh());
                }
            },
            |_, _, _, _| {},
        );
        measure.absolute().size_full()
    }

    pub fn width(&self) -> Pixels {
        self.bounds.get().size.width
    }

    pub fn height(&self) -> Pixels {
        self.bounds.get().size.height
    }

    pub fn top(&self) -> Pixels {
        self.bounds.get().top()
    }
}
