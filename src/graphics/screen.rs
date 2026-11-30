use crate::graphics::theme::THEME;
use crate::graphics::theme::Theme;
use crate::graphics::tile::TILES;
use crate::graphics::tile::Tiles;
use crate::model::coords::Coords;
use crate::model::element::Element;
use crate::model::game::Game;
use crate::model::path_finder::PathFinder;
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

const MAX_POSSIBLE_DESTINATION_MARK: usize = 100;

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

                let mut game = game_rc.borrow_mut();
                let current_direction = game.current_direction();
                let puzzle = game.puzzle();
                let mut path_finder = PathFinder::new(&puzzle);
                let sokoban_coords = puzzle.sokoban_coords();
                let crate_coords = puzzle.crate_coords();
                let possible_destinations_opt = if game.mark_impossible_dests() {
                    let possible_destinations =
                        path_finder.find_possible_destinations(sokoban_coords);
                    if possible_destinations.len() <= MAX_POSSIBLE_DESTINATION_MARK {
                        Some(possible_destinations)
                    } else {
                        game.stop_marking_impossible_dests();
                        None
                    }
                } else {
                    None
                };

                for row in 0..puzzle.height() {
                    for col in 0..puzzle.width() {
                        let coords = (row, col);
                        let element = puzzle.element_at(coords);
                        let uncovered_element = if DIGIT_COORDS.contains(&coords) {
                            Element::Outside
                        } else {
                            element.uncover()
                        };
                        // paint the uncovered element tile
                        let pixbuf = TILES.with(|cell| {
                            let tiles = cell.get_or_init(|| Tiles::new(THEME));
                            tiles.pixbuf_for_element(&uncovered_element)
                        });
                        let (x, y) = (
                            (col as f64 * UNIT as f64).round(),
                            (row as f64 * UNIT as f64).round(),
                        );
                        cr.set_source_pixbuf(&pixbuf.clone(), x, y);
                        cr.source().set_filter(Filter::Nearest);
                        cr.paint().expect("failed to paint sprite");

                        // paint the letter mark if any
                        if let Some(letter) = puzzle.find_mark_at_coords(coords) {
                            let pixbuf = TILES.with(|cell| {
                                let tiles = cell.get_or_init(|| Tiles::new(THEME));
                                let element = match letter {
                                    'a' => Element::Mark_A,
                                    'b' => Element::Mark_B,
                                    'c' => Element::Mark_C,
                                    _ => Element::Floor,
                                };
                                tiles.pixbuf_for_element(&element).clone()
                            });
                            cr.set_source_pixbuf(&pixbuf.clone(), x, y);
                            cr.paint().expect("failed to paint sprite");
                        };
                        // paint the "dark" element tile if this destination is not possible
                        if let Some(ref possible_destinations) = possible_destinations_opt
                            && (uncovered_element == Element::Floor
                                || uncovered_element == Element::Goal)
                            && !possible_destinations.contains(&coords)
                        {
                            let dark_element = if crate_coords.contains(&coords) {
                                Element::Dark_Goal
                            } else {
                                Element::Dark_Floor
                            };
                            let pixbuf = TILES.with(|cell| {
                                let tiles = cell.get_or_init(|| Tiles::new(THEME));
                                tiles.pixbuf_for_element(&dark_element).clone()
                            });
                            cr.set_source_pixbuf(&pixbuf.clone(), x, y);
                            cr.paint().expect("failed to paint sprite");
                        };
                        // paint the covering element (crate or sokoban)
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
                                tiles.pixbuf_for_element_in_direction(
                                    &final_element,
                                    &current_direction,
                                )
                            });
                            let (x, y) = (col as f64 * UNIT as f64, row as f64 * UNIT as f64);
                            cr.set_source_pixbuf(&pixbuf.clone(), x, y);
                            // cr.source().set_filter(Filter::Nearest);
                            cr.paint().expect("failed to paint sprite");
                        }
                    }
                }

                let level_index = game.level_index();
                this.paint_digit(level_index % 10, (0, 1), cr);
                this.paint_digit(level_index / 10, (0, 0), cr);

                let moves_nb = game.moves().len();
                this.paint_digit(moves_nb % 10, (0, 23), cr);
                this.paint_digit((moves_nb / 10) % 10, (0, 22), cr);
                this.paint_digit((moves_nb / 100) % 10, (0, 21), cr);
                this.paint_digit((moves_nb / 1000) % 10, (0, 20), cr);
            }
        ));
    }

    pub fn paint_digit(&self, digit: usize, coords: Coords, cr: &gtk::cairo::Context) {
        let element = Element::try_from(digit + Element::Digit_0 as usize)
            .expect("element index out of range");
        let (row, col) = coords;
        let (x, y) = (col as f64 * UNIT as f64, row as f64 * UNIT as f64);
        let pixbuf = TILES.with(|cell| {
            let tiles = cell.get_or_init(|| Tiles::new(THEME));
            tiles.pixbuf_for_element(&element)
        });
        cr.set_source_pixbuf(&pixbuf, x, y);
        cr.source().set_filter(Filter::Nearest);
        cr.paint().expect("failed to paint sprite");
    }
}
