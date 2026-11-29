use crate::Direction;
use crate::Puzzle;
use crate::graphics::theme::Theme;
use crate::graphics::unit::UNIT;
use crate::model::coords::MAX_COL;
use crate::model::coords::MAX_ROW;
use crate::model::element::ELEMENT_MAX;
use crate::model::element::Element;
use crate::model::puzzle;
use glib::clone;
use gtk::gdk::prelude::GdkCairoContextExt;
use gtk::gdk_pixbuf::Pixbuf;
use gtk::prelude::DrawingAreaExtManual;
use gtk::{Application, DrawingArea};
use std::cell::OnceCell;
use std::cell::RefCell;
use std::rc::Rc;

thread_local! {
    pub static TILES: OnceCell<Tiles> = const { OnceCell::new() };
}

pub struct Tiles {
    theme: Theme,
    pixbufs: Vec<Pixbuf>,
}

impl Tiles {
    pub fn new(theme: Theme) -> Self {
        let pixbufs = (0usize..ELEMENT_MAX)
            .map(|element_index| {
                let element = Element::try_from(element_index).expect("element index out of range");
                pixbuf_for(element, &theme)
            })
            .collect();
        Self { theme, pixbufs }
    }

    pub fn pixbuf_for_element(&self, element: &Element) -> Pixbuf {
        let element_index = *element as usize;
        self.pixbufs[element_index].clone()
    }
    pub fn pixbuf_for_element_in_direction(
        &self,
        element: &Element,
        direction: &Direction,
    ) -> Pixbuf {
        let element_index = if *element == Element::Sokoban || *element == Element::OnGoal {
            (match direction {
                Direction::Up => Element::Up,
                Direction::Right => Element::Right,
                Direction::Down => Element::Down,
                Direction::Left => Element::Left,
            }) as usize
        } else {
            *element as usize
        };
        self.pixbufs[element_index].clone()
    }
}

pub fn pixbuf_for(element: Element, theme: &Theme) -> Pixbuf {
    let tile_name = match theme {
        Theme::Ascii => match element {
            Element::Outside => "outside_char",
            Element::Grass_1 => "grass_1_char",
            Element::Grass_2 => "grass_2_char",
            Element::Wall => "wall_char",
            Element::Floor => "floor_char",
            Element::Goal => "goal_char",
            Element::Crate => "crate_char",
            Element::Stored => "stored_char",
            Element::Sokoban => "sokoban_char",
            Element::Mark_A => "mark_a",
            Element::Mark_B => "mark_b",
            Element::Mark_C => "mark_c",
            Element::Left => "arrow_left",
            Element::Up => "arrow_up",
            Element::Right => "arrow_right",
            Element::Down => "arrow_down",
            Element::OnGoal => "on_goal_char",
            Element::Mark_Lower_A => "mark_a",
            Element::Mark_Lower_B => "mark_b",
            Element::Mark_Lower_C => "mark_c",
            Element::Digit_0 => "0_char",
            Element::Digit_1 => "1_char",
            Element::Digit_2 => "2_char",
            Element::Digit_3 => "3_char",
            Element::Digit_4 => "4_char",
            Element::Digit_5 => "5_char",
            Element::Digit_6 => "6_char",
            Element::Digit_7 => "7_char",
            Element::Digit_8 => "8_char",
            Element::Digit_9 => "9_char",
            _ => "floor_char",
        },
        Theme::Icons => match element {
            Element::Outside => "outside",
            Element::Grass_1 => "grass_1",
            Element::Grass_2 => "grass_2",
            Element::Wall => "wall",
            Element::Floor => "floor",
            Element::Goal => "goal",
            Element::Crate => "crate",
            Element::Stored => "stored",
            Element::Sokoban => "sokoban",
            Element::Mark_A => "mark_a",
            Element::Mark_B => "mark_b",
            Element::Mark_C => "mark_c",
            Element::Left => "arrow_left",
            Element::Up => "arrow_up",
            Element::Right => "arrow_right",
            Element::Down => "arrow_down",
            Element::OnGoal => "sokoban",
            Element::Mark_Lower_A => "mark_a",
            Element::Mark_Lower_B => "mark_b",
            Element::Mark_Lower_C => "mark_c",
            Element::Digit_0 => "0_char",
            Element::Digit_1 => "1_char",
            Element::Digit_2 => "2_char",
            Element::Digit_3 => "3_char",
            Element::Digit_4 => "4_char",
            Element::Digit_5 => "5_char",
            Element::Digit_6 => "6_char",
            Element::Digit_7 => "7_char",
            Element::Digit_8 => "8_char",
            Element::Digit_9 => "9_char",
            Element::Dark_Floor => "dark_floor",
            Element::Dark_Goal => "dark_goal",
            _ => "floor_char",
        },
    };
    let resource_file_name = format!("/com/example/MyApp/images/{}.png", tile_name);
    let pixbuf = Pixbuf::from_resource(&resource_file_name).expect(&format!(
        "can't create pixpuf from resource {}",
        resource_file_name
    ));
    pixbuf
}
