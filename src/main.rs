use crate::graphics::screen::Screen;
use crate::gdk::Key;
use crate::graphics::tile::TILES;
use crate::graphics::tile::Theme;
use crate::graphics::tile::Tiles;
use crate::model::coords::Coords;
use crate::model::coords::MAX_COL;
use crate::model::coords::MAX_ROW;
use crate::model::direction::Direction;
use crate::model::element::Element;
use crate::model::game::Game;
use crate::model::level::Level;
use crate::model::level::levels_from_bytes;
use crate::model::puzzle::Puzzle;
use glib::clone;
use gtk::cairo::Antialias;
use gtk::cairo::Filter;
use gtk::gdk;
use gtk::gdk::prelude::GdkCairoContextExt;
use gtk::gdk_pixbuf::Pixbuf;
use gtk::prelude::DrawingAreaExtManual;
use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, DrawingArea, Picture, gio, glib};
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

pub mod graphics;
pub mod model;

const UNIT: f64 = 32.0;
const THEME: Theme = Theme::Icons;

fn main() -> glib::ExitCode {
    gio::resources_register_include!("myapp.gresource").expect("Failed to register resources.");

    let app = Application::builder()
        .application_id("com.example.MyApp")
        .build();

    app.connect_activate(build_ascii_char_ui);
    app.run()
}

const DIGIT_COORDS: &[(usize, usize)] = &[(0, 0), (0, 1), (0, 20), (0, 21), (0, 22), (0, 23)];

pub fn build_ascii_char_ui(app: &Application) {
    let drawing_area = DrawingArea::builder()
        .content_width(MAX_COL as i32 * UNIT as i32)
        .content_height(MAX_ROW as i32 * UNIT as i32)
        .build();

    let mut game = Game::new();
    game.current_level();
    let game_rc = Rc::new(RefCell::new(game));
    let auto_mode_timer_on_rc = Rc::new(Cell::new(false));
    let solved_blinking_timer_on_rc = Rc::new(Cell::new(false));
    let star_on_crate_rc = Rc::new(Cell::new(false));
    let solved_blinking_on_rc = Rc::new(Cell::new(false));
    let screen = Screen::new();
    let screen_rc = Rc::new(RefCell::new(screen)); 

    drawing_area.set_draw_func(clone!(
        #[strong]
        game_rc,
        #[strong]
        screen_rc,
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
                            if screen_rc.borrow().star_on_crate() {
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
            let unit_element = Element::try_from((level_index % 10) + Element::Digit_0 as usize)
                .expect("element index out of range");
            let tens_element = Element::try_from((level_index / 10) + Element::Digit_0 as usize)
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
    let key_controller = gtk::EventControllerKey::new();
    key_controller.connect_key_pressed(glib::clone!(
        #[weak]
        app,
        #[strong]
        game_rc,
        #[strong]
        auto_mode_timer_on_rc,
        #[strong]
        screen_rc,
        #[strong]
        solved_blinking_on_rc,
        #[strong]
        drawing_area,
        #[upgrade_or]
        glib::Propagation::Proceed,
        move |_controller, keyval, _keycode, state| {
            let auto_mode_timer_on = auto_mode_timer_on_rc.get();
            if auto_mode_timer_on {
                glib::Propagation::Stop
            } else {
                match keyval {
                    gdk::Key::l => {
                        {
                            let mut game = game_rc.borrow_mut();
                            game.load_level();
                        }
                        drawing_area.queue_draw();
                        set_auto_mode_timer(
                            game_rc.clone(),
                            auto_mode_timer_on_rc.clone(),
                            solved_blinking_on_rc.clone(),
                            screen_rc.clone(),
                            &drawing_area,
                        );
                        if game_rc.borrow().puzzle().is_solved() && !solved_blinking_on_rc.get() {
                            set_solved_blinking_timer(
                                game_rc.clone(),
                                solved_blinking_timer_on_rc.clone(),
                                screen_rc.clone(),
                                &drawing_area,
                            );
                            solved_blinking_on_rc.set(true);
                        };
                        glib::Propagation::Proceed
                    }
                    gdk::Key::q => {
                        {
                            let mut game = game_rc.borrow_mut();
                            game.quit(true);
                        }

                        app.quit();
                        glib::Propagation::Stop
                    }
                    gdk::Key::Q => {
                        {
                            let mut game = game_rc.borrow_mut();
                            game.quit(false);
                        }

                        app.quit();
                        glib::Propagation::Stop
                    }
                    gdk::Key::A => {
                        let mut game = game_rc.borrow_mut();
                        game.mark('a');
                        glib::Propagation::Proceed
                    }
                    gdk::Key::B => {
                        let mut game = game_rc.borrow_mut();
                        game.mark('b');
                        glib::Propagation::Proceed
                    }
                    gdk::Key::C => {
                        let mut game = game_rc.borrow_mut();
                        game.mark('c');
                        glib::Propagation::Proceed
                    }
                    gdk::Key::a => {
                        {
                            let mut game = game_rc.borrow_mut();
                            game.goto('a');
                        };
                        set_auto_mode_timer(
                            game_rc.clone(),
                            auto_mode_timer_on_rc.clone(),
                            solved_blinking_on_rc.clone(),
                            screen_rc.clone(),
                            &drawing_area,
                        );
                        glib::Propagation::Proceed
                    }
                    gdk::Key::b => {
                        {
                            let mut game = game_rc.borrow_mut();
                            game.goto('b');
                        };
                        set_auto_mode_timer(
                            game_rc.clone(),
                            auto_mode_timer_on_rc.clone(),
                            solved_blinking_on_rc.clone(),
                            screen_rc.clone(),
                            &drawing_area,
                        );
                        glib::Propagation::Proceed
                    }
                    gdk::Key::c => {
                        {
                            let mut game = game_rc.borrow_mut();
                            game.goto('c');
                        };
                        set_auto_mode_timer(
                            game_rc.clone(),
                            auto_mode_timer_on_rc.clone(),
                            solved_blinking_on_rc.clone(),
                            screen_rc.clone(),
                            &drawing_area,
                        );
                        glib::Propagation::Proceed
                    }
                    gdk::Key::asterisk => {
                        {
                            let mut game = game_rc.borrow_mut();
                            game.restart();
                        }
                        drawing_area.queue_draw();
                        glib::Propagation::Proceed
                    }
                    gdk::Key::question => {
                        {
                            let game = game_rc.borrow();
                            let history = game.directions();
                            for direction in history.iter() {
                                println!("{:?}", direction);
                            }
                        }
                        glib::Propagation::Proceed
                    }
                    gdk::Key::u | gdk::Key::BackSpace => {
                        {
                            let mut game = game_rc.borrow_mut();
                            game.undo();
                        }
                        drawing_area.queue_draw();
                        glib::Propagation::Proceed
                    }
                    gdk::Key::n | gdk::Key::Tab => {
                        {
                            let mut game = game_rc.borrow_mut();
                            if game.puzzle_solved() {
                                game.next_level();
                            }
                        };
                        solved_blinking_on_rc.set(false); 
                        drawing_area.queue_draw();
                        glib::Propagation::Proceed
                    }
                    gdk::Key::p => {
                        {
                            let mut game = game_rc.borrow_mut();
                            game.previous_level();
                        }
                        solved_blinking_on_rc.set(false); 
                        drawing_area.queue_draw();
                        glib::Propagation::Proceed
                    }
                    gdk::Key::Right
                    | gdk::Key::r
                    | gdk::Key::Left
                    | gdk::Key::t
                    | gdk::Key::Down
                    | gdk::Key::s
                    | gdk::Key::Up
                    | gdk::Key::d => {
                        let direction = match keyval {
                            gdk::Key::Right | gdk::Key::r => Direction::Right,
                            gdk::Key::Left | gdk::Key::t => Direction::Left,
                            gdk::Key::Up | gdk::Key::d => Direction::Up,
                            gdk::Key::Down | gdk::Key::s => Direction::Down,
                            _ => Direction::Right,
                        };
                        {
                            let mut game = game_rc.borrow_mut();
                            game.move_towards(direction);
                        };
                        let is_solved = {
                            let game = game_rc.borrow();
                            game.puzzle().is_solved()
                        };
                        if is_solved && !solved_blinking_on_rc.get() {
                            set_solved_blinking_timer(
                                game_rc.clone(),
                                solved_blinking_timer_on_rc.clone(),
                                screen_rc.clone(),
                                &drawing_area,
                            );
                            solved_blinking_on_rc.set(true);
                        };
                        drawing_area.queue_draw();
                        glib::Propagation::Proceed
                    }
                    _ => glib::Propagation::Proceed,
                }
            }
        }
    ));

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Sokoban")
        .child(&drawing_area)
        .build();

    window.add_controller(key_controller);
    window.present();
}
pub fn set_auto_mode_timer(
    game_rc: Rc<RefCell<Game>>,
    auto_mode_timer_on_rc: Rc<Cell<bool>>,
    solved_blinking_on_rc: Rc<Cell<bool>>,
    screen_rc: Rc<RefCell<Screen>>,
    drawing_area: &gtk::DrawingArea,
) {
    glib::timeout_add_local(
        Duration::from_millis(10),
        clone!(
            #[strong]
            game_rc,
            #[strong]
            auto_mode_timer_on_rc,
            #[strong]
            solved_blinking_on_rc,
            #[strong]
            screen_rc,
            #[strong]
            drawing_area,
            move || {
                let auto_mode = {
                    let mut game = game_rc.borrow_mut();
                    if game.auto_mode() {
                        game.auto();
                        true
                    } else {
                        false
                    }
                };
                if game_rc.borrow().puzzle().is_solved() && !solved_blinking_on_rc.get() {
                    set_solved_blinking_timer(
                        game_rc.clone(),
                        solved_blinking_on_rc.clone(),
                        screen_rc.clone(),
                        &drawing_area,
                    );
                    solved_blinking_on_rc.set(true);
                };
                drawing_area.queue_draw();
                if auto_mode {
                    glib::ControlFlow::Continue
                } else {
                    auto_mode_timer_on_rc.set(false);
                    glib::ControlFlow::Break
                }
            }
        ),
    );
}

pub fn set_solved_blinking_timer(
    game_rc: Rc<RefCell<Game>>,
    solved_blinking_timer_on_rc: Rc<Cell<bool>>,
    screen_rc: Rc<RefCell<Screen>>,
    drawing_area: &gtk::DrawingArea,
) {
    glib::timeout_add_local(
        Duration::from_millis(250),
        clone!(
            #[strong]
            game_rc,
            #[strong]
            solved_blinking_timer_on_rc,
            #[strong]
            screen_rc,
            #[strong]
            drawing_area,
            move || {
                if game_rc.borrow().puzzle().is_solved() {
                    let screen = screen_rc.borrow();
                    let appear = screen.star_on_crate();
                    screen.set_star_on_crate(!appear);

                    drawing_area.queue_draw();
                    glib::ControlFlow::Continue
                } else {
                    screen_rc.borrow().set_star_on_crate(false);
                    glib::ControlFlow::Break
                }
            }
        ),
    );
}
