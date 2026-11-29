use gtk::prelude::WidgetExt;
use crate::Game;
use crate::RefCell;
use glib::clone;
use gtk::DrawingArea;
use gtk::prelude::DrawingAreaExtManual;
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

#[derive(Clone)]
pub struct Screen {
    star_on_crate_rc: Rc<Cell<bool>>,
    blinking_stars_rc: Rc<Cell<bool>>,
}

impl Screen {
    pub fn new() -> Self {
        Self {
            star_on_crate_rc: Rc::new(Cell::new(false)),
            blinking_stars_rc: Rc::new(Cell::new(false)),
        }
    }

    pub fn star_on_crate(&self) -> bool {
        self.star_on_crate_rc.get()
    }

    pub fn set_star_on_crate(&self, value: bool) {
        self.star_on_crate_rc.set(value)
    }

    pub fn blinking_stars(&self) -> bool {
        self.blinking_stars_rc.get()
    }

    pub fn set_blinking_stars(&self, value: bool) {
        self.blinking_stars_rc.set(value)
    }

    pub fn set_blinking_stars_timer(&self, game_rc: Rc<RefCell<Game>>, drawing_area: &DrawingArea) {
        if !self.blinking_stars() {
            self.set_blinking_stars(true);
            glib::timeout_add_local(
                Duration::from_millis(250),
                clone!(
                    #[strong]
                    game_rc,
                    #[strong]
                    drawing_area,
                    #[strong(rename_to = this)]
                    self,
                    move || {
                        if game_rc.borrow().puzzle().is_solved() {
                            let appear = this.star_on_crate();
                            this.set_star_on_crate(!appear);
                            drawing_area.queue_draw();
                            glib::ControlFlow::Continue
                        } else {
                            this.set_star_on_crate(false);
                            this.set_blinking_stars(false);
                            glib::ControlFlow::Break
                        }
                    }
                ),
            );
        }
    }
}
