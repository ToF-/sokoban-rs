use std::cell::Cell;
use std::rc::Rc;

pub struct Screen {
    star_on_crate_rc: Rc<Cell<bool>>,
}

impl Screen {
    pub fn new() -> Self {
        Self {
            star_on_crate_rc: Rc::new(Cell::new(false)),
        }
    }

    pub fn star_on_crate(&self) -> bool {
        self.star_on_crate_rc.get()
    }

    pub fn set_star_on_crate(&self, value: bool) {
        self.star_on_crate_rc.set(value)
    }
}
