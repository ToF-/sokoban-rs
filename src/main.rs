use crate::gdk::Key;
use crate::graphics::screen::Screen;
use crate::graphics::theme::Theme;
use crate::graphics::tile::TILES;
use crate::graphics::tile::Tiles;
use crate::graphics::unit::UNIT;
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

fn main() -> glib::ExitCode {
    gio::resources_register_include!("myapp.gresource").expect("Failed to register resources.");

    let app = Application::builder()
        .application_id("com.example.MyApp")
        .build();

    app.connect_activate(build_ui);
    app.run()
}

pub fn build_ui(app: &Application) {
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
    let screen = Screen::new(&drawing_area);
    screen.set_draw_func(game_rc.clone());
    let screen_rc = Rc::new(RefCell::new(screen));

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
        drawing_area,
        #[upgrade_or]
        glib::Propagation::Proceed,
        move |_controller, keyval, _keycode, state| {
            let auto_mode_timer_on = auto_mode_timer_on_rc.get();
            let auto_mode = {
                let game = game_rc.borrow();
                game.auto_mode()
            };
            if auto_mode {
                let mut game = game_rc.borrow_mut();
                game.set_auto_mode(false);
                glib::Propagation::Stop
            } else {
                match keyval {
                    gdk::Key::l => {
                        {
                            let mut game = game_rc.borrow_mut();
                            game.load_level();
                            game.set_auto_mode(true);
                        }
                        drawing_area.queue_draw();
                        set_auto_mode_timer(
                            game_rc.clone(),
                            auto_mode_timer_on_rc.clone(),
                            screen_rc.clone(),
                            &drawing_area,
                        );
                        let game = game_rc.borrow();
                        if game.puzzle().is_solved() {
                            screen_rc
                                .borrow()
                                .set_blinking_stars_timer(game_rc.clone(), &drawing_area)
                        };
                        glib::Propagation::Stop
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
                    gdk::Key::A | gdk::Key::B | gdk::Key::C => {
                        {
                            let mut game = game_rc.borrow_mut();
                            let letter = match keyval {
                                gdk::Key::A => 'a',
                                gdk::Key::B => 'b',
                                gdk::Key::C => 'c',
                                _ => 'c',
                            };
                            game.mark(letter);
                        };
                        drawing_area.queue_draw();
                        glib::Propagation::Stop
                    }
                    gdk::Key::a | gdk::Key::b | gdk::Key::c => {
                        {
                            let mut game = game_rc.borrow_mut();
                            let letter = match keyval {
                                gdk::Key::a => 'a',
                                gdk::Key::b => 'b',
                                gdk::Key::c => 'c',
                                _ => 'c',
                            };
                            game.goto(letter);
                        };
                        set_auto_mode_timer(
                            game_rc.clone(),
                            auto_mode_timer_on_rc.clone(),
                            screen_rc.clone(),
                            &drawing_area,
                        );
                        glib::Propagation::Stop
                    }
                    gdk::Key::asterisk => {
                        {
                            let mut game = game_rc.borrow_mut();
                            game.restart();
                        }
                        drawing_area.queue_draw();
                        glib::Propagation::Stop
                    }
                    gdk::Key::question => {
                        {
                            let game = game_rc.borrow();
                            let history = game.directions();
                            for direction in history.iter() {
                                println!("{:?}", direction);
                            }
                        }
                        glib::Propagation::Stop
                    }
                    gdk::Key::u | gdk::Key::BackSpace => {
                        {
                            let mut game = game_rc.borrow_mut();
                            game.undo();
                        }
                        drawing_area.queue_draw();
                        glib::Propagation::Stop
                    }
                    gdk::Key::n | gdk::Key::Tab => {
                        {
                            let mut game = game_rc.borrow_mut();
                            game.next_level();
                        };
                        drawing_area.queue_draw();
                        glib::Propagation::Stop
                    }
                    gdk::Key::p => {
                        {
                            let mut game = game_rc.borrow_mut();
                            game.previous_level();
                        }
                        drawing_area.queue_draw();
                        glib::Propagation::Stop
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
                        let game = game_rc.borrow();
                        if game.puzzle().is_solved() {
                            screen_rc
                                .borrow()
                                .set_blinking_stars_timer(game_rc.clone(), &drawing_area);
                        };
                        drawing_area.queue_draw();
                        glib::Propagation::Stop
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
                if let Ok(game) = game_rc.try_borrow() {
                    if game.puzzle().is_solved() {
                        screen_rc
                            .borrow()
                            .set_blinking_stars_timer(game_rc.clone(), &drawing_area);
                    }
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
