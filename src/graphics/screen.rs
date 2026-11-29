
use crate::graphics::theme::THEME;
use crate::graphics::theme::Theme;
use crate::graphics::tile::TILES;
use crate::graphics::tile::Tiles;
use crate::model::element::Element;
use crate::model::game::Game;
use glib::clone;
use gtk::DrawingArea;
use gtk::cairo::Antialias;
use gtk::cairo::Filter;
use gtk::prelude::DrawingAreaExtManual;
use gtk::prelude::GdkCairoContextExt;
use gtk::prelude::WidgetExt;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

const UNIT: f64 = 32.0;

const DIGIT_COORDS: &[(usize, usize)] = &[(0, 0), (0, 1), (0, 20), (0, 21), (0, 22), (0, 23)];

#[derive(Clone)]
pub struct Screen {
    drawing_area: DrawingArea,
    star_on_crate_rc: Rc<Cell<bool>>,
    blinking_stars_rc: Rc<Cell<bool>>,
}

impl Screen {
    pub fn new(drawing_area: &DrawingArea) -> Self {
        Self {
            drawing_area: drawing_area.clone(),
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
    pub fn set_draw_func(&self, game_rc: Rc<RefCell<Game>>) {
        self.drawing_area.set_draw_func(clone!(
            #[strong]
            game_rc,
            #[strong(rename_to = this)]
            self,
            move |_area, cr, _width, _height| {
                cr.set_source_rgb(223.0 / 255.0, 215.0 / 255.0, 207.0 / 255.0);
                cr.set_antialias(Antialias::None);
                cr.paint().expect("invalid cairo surface state");

                let game = game_rc.borrow_mut();
                let current_direction = game.current_direction();
                let puzzle = game.puzzle();

                for row in 0..puzzle.height() {
                    for col in 0..puzzle.width() {
                        let coords = (row, col);
                        let element = puzzle.element_at(coords);
                        let uncovered_element = if DIGIT_COORDS.contains(&coords) {
                            Element::Outside
                        } else {
                            element.uncover()
                        };
                        let pixbuf = TILES.with(|cell| {
                            let tiles = cell.get_or_init(|| Tiles::new(THEME));
                            tiles.pixbuf(&uncovered_element, &current_direction)
                        });
                        let (x, y) = (
                            (col as f64 * UNIT as f64).round(),
                            (row as f64 * UNIT as f64).round(),
                        );
                        cr.set_source_pixbuf(&pixbuf.clone(), x, y);
                        cr.source().set_filter(Filter::Nearest);
                        cr.paint().expect("failed to paint sprite");
                        if let Some(letter) = puzzle.find_mark_at_coords(coords) {
                            let pixbuf = TILES.with(|cell| {
                                let tiles = cell.get_or_init(|| Tiles::new(THEME));
                                let element = match letter {
                                    'a' => Element::Digit_0,
                                    'b' => Element::Mark_B,
                                    'c' => Element::Mark_C,
                                    _ => Element::Floor,
                                };
                                tiles.pixbuf(&element, &current_direction).clone()
                            });
                            cr.set_source_pixbuf(&pixbuf.clone(), x, y);
                            cr.paint().expect("failed to paint sprite");
                        };
                        if uncovered_element != element && uncovered_element != Element::Outside {
                            let final_element = if element == Element::Stored {
                                if this.star_on_crate() {
                                    Element::Stored
                                } else {
                                    Element::Crate
                                }
                            } else {
                                element
                            };
                            let pixbuf = TILES.with(|cell| {
                                let tiles = cell.get_or_init(|| Tiles::new(THEME));
                                tiles.pixbuf(&final_element, &current_direction)
                            });
                            let (x, y) = (col as f64 * UNIT as f64, row as f64 * UNIT as f64);
                            cr.set_source_pixbuf(&pixbuf.clone(), x, y);
                            // cr.source().set_filter(Filter::Nearest);
                            cr.paint().expect("failed to paint sprite");
                        }
                    }
                }

                let level_index = game.level_index();
                let unit_element =
                    Element::try_from((level_index % 10) + Element::Digit_0 as usize)
                        .expect("element index out of range");
                let tens_element =
                    Element::try_from((level_index / 10) + Element::Digit_0 as usize)
                        .expect("Element index out of range");
                let (x, y) = ((0.0 * UNIT as f64).round(), (0.0 * UNIT as f64).round());
                let pixbuf = TILES.with(|cell| {
                    let tiles = cell.get_or_init(|| Tiles::new(THEME));
                    tiles.pixbuf(&tens_element, &current_direction)
                });
                cr.set_source_pixbuf(&pixbuf.clone(), x, y);
                cr.source().set_filter(Filter::Nearest);
                cr.paint().expect("failed to paint sprite");
                let level_index = game.level_index();
                let (x, y) = ((1.0 * UNIT as f64).round(), (0.0 * UNIT as f64).round());
                let pixbuf = TILES.with(|cell| {
                    let tiles = cell.get_or_init(|| Tiles::new(THEME));
                    tiles.pixbuf(&unit_element, &current_direction)
                });
                cr.set_source_pixbuf(&pixbuf.clone(), x, y);
                cr.source().set_filter(Filter::Nearest);
                cr.paint().expect("failed to paint sprite");
            }
        ));
    }
}
