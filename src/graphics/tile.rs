use crate::Puzzle;
use crate::UNIT;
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

pub enum Theme {
    Ascii,
    Icons,
}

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

    pub fn pixbuf(&self, element: &Element) -> Pixbuf {
        let element_index = *element as usize;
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
            _ => "floor_char",
        },
    };
    let resource_file_name = format!("/com/example/MyApp/images/{}.png", tile_name);
    let pixbuf = Pixbuf::from_resource(&resource_file_name).expect("can't create pixpuf from resource");
    pixbuf
}
thread_local! {
pub static CHAR_TILES: OnceCell<CharTiles> = const { OnceCell::new() };
}

pub const CHAR_ELEMENT_MAX: usize = 13;

pub struct CharTiles {
    tiles: Vec<Pixbuf>,
}

impl CharTiles {
    pub fn from_picture_files(graphic: bool) -> Self {
        let pixbufs = (0usize..CHAR_ELEMENT_MAX)
            .map(|index| {
                let element = Self::char_element(index);
                if graphic {
                    make_graphic_tile(&element)
                } else {
                    make_char_tile(&element)
                }
            })
            .collect();
        Self { tiles: pixbufs }
    }

    pub fn char_element(index: usize) -> Element {
        match index {
            0 => Element::Outside,
            1 => Element::Grass_1,
            2 => Element::Grass_2,
            3 => Element::Crate,
            4 => Element::Floor,
            5 => Element::Goal,
            6 => Element::Sokoban,
            7 => Element::Stored,
            8 => Element::Wall,
            9 => Element::OnGoal,
            10 => Element::Mark_A,
            11 => Element::Mark_B,
            12 => Element::Mark_C,
            _ => Element::Outside,
        }
    }

    pub fn pixbuf(&self, index: usize) -> Pixbuf {
        self.tiles[index].clone()
    }
}

pub fn char_tile_pixbuf(element: &Element) -> Pixbuf {
    CHAR_TILES.with(|cell| {
        let char_tiles = cell.get_or_init(|| CharTiles::from_picture_files(false));
        let index = match element {
            Element::Outside => 0,
            Element::Grass_1 => 1,
            Element::Grass_2 => 2,
            Element::Crate => 3,
            Element::Floor => 4,
            Element::Goal => 5,
            Element::Sokoban => 6,
            Element::Stored => 7,
            Element::Wall => 8,
            Element::OnGoal => 9,
            Element::Mark_A => 10,
            Element::Mark_B => 11,
            Element::Mark_C => 12,
            _ => 0,
        };
        char_tiles.pixbuf(index).clone()
    })
}

pub fn make_char_tile(element: &Element) -> Pixbuf {
    let tile_name = match element {
        Element::Outside => "outside_char",
        Element::Grass_1 => "grass_1_char",
        Element::Grass_2 => "grass_2_char",
        Element::Floor => "floor_char",
        Element::Goal => "goal_char",
        Element::Sokoban => "sokoban_char",
        Element::Crate => "crate_char",
        Element::Stored => "stored_char",
        Element::Wall => "wall_char",
        Element::Mark_A => "mark_a",
        Element::Mark_B => "mark_b",
        Element::Mark_C => "mark_c",
        Element::OnGoal => "on_goal_char",
        _ => "floor_char",
    };
    let file_name = format!("/com/example/MyApp/images/{}.png", tile_name);
    let pixbuf = Pixbuf::from_resource(&file_name).expect("can't create pixpuf from resource");
    pixbuf
}

pub fn make_graphic_tile(element: &Element) -> Pixbuf {
    let tile_name = match element {
        Element::Outside => "outside",
        Element::Grass_1 => "grass_1",
        Element::Grass_2 => "grass_2",
        Element::Floor => "floor",
        Element::Goal => "goal",
        Element::Sokoban => "sokoban",
        Element::Crate => "crate",
        Element::Stored => "stored",
        Element::Wall => "wall",
        Element::Mark_A => "mark_a",
        Element::Mark_B => "mark_b",
        Element::Mark_C => "mark_c",
        Element::OnGoal => "sokoban",
        _ => "floor",
    };
    let file_name = format!("/com/example/MyApp/images/{}.png", tile_name);
    let pixbuf = Pixbuf::from_resource(&file_name).expect("can't create pixpuf from resource");
    pixbuf
}
