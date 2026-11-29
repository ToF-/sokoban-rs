use crate::Direction;
use crate::Direction::Down;
use crate::Direction::Left;
use crate::Direction::Right;
use crate::Direction::Up;
use crate::Puzzle;
use crate::model::coords::Coords;
use crate::model::coords::adjacent;
use crate::model::direction;
use crate::model::element;
use crate::model::element::Element;
use crate::model::puzzle;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;

#[derive(Debug)]
pub struct PathFinder {
    blocks: HashSet<Coords>,
}

impl PathFinder {
    pub fn new(puzzle: &Puzzle) -> Self {
        let mut blocks = HashSet::new();
        for row in 0..puzzle.height() {
            for col in 0..puzzle.width() {
                let coords = (row, col);
                let element = puzzle.element_at((row, col));
                if element == Element::Wall
                    || element == Element::Crate
                    || element == Element::Stored
                {
                    let _ = blocks.insert(coords);
                }
            }
        }
        Self { blocks: blocks }
    }

    fn possible_moves(&self, origin: Coords) -> Vec<Coords> {
        let mut result = Vec::new();
        for direction in [Up, Right, Down, Left] {
            if let Some(coords) = adjacent(origin, direction)
                && !self.blocks.contains(&coords)
            {
                result.push(coords)
            }
        }
        result
    }

    fn path_from(target: Coords, moves: &HashMap<Coords, Option<Coords>>) -> Vec<Direction> {
        let mut result = Vec::new();
        let mut coords = target;
        while let Some(previous_opt) = moves.get(&coords) {
            if let Some(previous) = previous_opt {
                let direction = Direction::between(*previous, coords);
                result.insert(0, direction);
                coords = *previous
            } else {
                return result;
            }
        }
        result
    }

    pub fn find_path(&mut self, origin: Coords, target: Coords) -> Option<Vec<Direction>> {
        let mut to_visit: VecDeque<(Coords, Option<Coords>)> = VecDeque::new();
        let mut visited: HashSet<Coords> = HashSet::new();
        let mut moves: HashMap<Coords, Option<Coords>> = HashMap::new();
        let mut found = false;
        to_visit.push_back((origin, None));
        while let Some((position, previous)) = to_visit.pop_front() {
            let _ = moves.insert(position, previous);
            if position == target {
                found = true;
                break;
            } else {
                for direction in [
                    Direction::Up,
                    Direction::Right,
                    Direction::Down,
                    Direction::Left,
                ] {
                    if let Some(destination) = adjacent(position, direction)
                        && !self.blocks.contains(&destination)
                        && !visited.contains(&destination)
                    {
                        to_visit.push_back((destination, Some(position)));
                    }
                }
                let _ = visited.insert(position);
            };
        }
        if found {
            Some(Self::path_from(target, &moves))
        } else {
            None
        }
    }

    pub fn find_possible_destinations(&mut self, origin: Coords) -> HashSet<Coords> {
        let mut to_visit: VecDeque<Coords> = VecDeque::new();
        let mut visited: HashSet<Coords> = HashSet::new();
        to_visit.push_back(origin);
        while let Some(position) = to_visit.pop_front() {
            for direction in [
                Direction::Up,
                Direction::Right,
                Direction::Down,
                Direction::Left,
            ] {
                if let Some(destination) = adjacent(position, direction)
                    && !self.blocks.contains(&destination)
                    && !visited.contains(&destination)
                {
                    to_visit.push_back(destination);
                }
            }
            visited.insert(position);
        }
        visited.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Level;
    use gtk::gio;

    fn puzzle_1() -> Puzzle {
        gio::resources_register_include!("myapp.gresource").expect("Failed to register resources.");
        let bytes = gio::resources_lookup_data(
            "/com/example/MyApp/files/level_01.txt",
            gio::ResourceLookupFlags::NONE,
        )
        .expect("Failed to find resource");
        let level = Level::from_bytes(&bytes);
        Puzzle::from_level(&level)
    }

    #[test]
    fn path_finder_finds_a_path_in_a_puzzle_if_unencumbered_by_crates() {
        let puzzle = puzzle_1();
        let coords = puzzle.sokoban_coords();
        let coords_up = adjacent(coords, Direction::Up).expect("can't access coords");
        let mut path_finder = PathFinder::new(&puzzle_1());
        let result = path_finder.find_path(coords, coords_up);
        assert_eq!(Some(vec![Direction::Up]), result);

        let coords_up_left_left_left = adjacent(coords, Direction::Up)
            .and_then(|pos| adjacent(pos, Direction::Left))
            .and_then(|pos| adjacent(pos, Direction::Left))
            .and_then(|pos| adjacent(pos, Direction::Left))
            .expect("can't access coords");

        let mut path_finder = PathFinder::new(&puzzle_1());
        let result = path_finder.find_path(coords, coords_up_left_left_left);
        assert_eq!(
            Some(vec![
                Direction::Up,
                Direction::Left,
                Direction::Left,
                Direction::Left
            ]),
            result
        );
        let mut path_finder = PathFinder::new(&puzzle_1());
        let result = path_finder
            .find_path(coords, (coords.0 - 2, coords.1 + 6))
            .expect("didn't find a path");
        assert_eq!(8, result.len());
    }

    #[test]
    fn path_finder_finds_possible_destinations_from_a_position() {
        let coords = puzzle_1().sokoban_coords();
        let mut path_finder = PathFinder::new(&puzzle_1());
        let mut result: Vec<Coords> =
            Vec::from_iter(path_finder.find_possible_destinations(coords));
        let expected = vec![
            (9, 11),
            (10, 11),
            (11, 11),
            (11, 17),
            (11, 18),
            (11, 19),
            (11, 20),
            (12, 9),
            (12, 10),
            (12, 11),
            (12, 12),
            (12, 13),
            (12, 14),
            (12, 15),
            (12, 16),
            (12, 17),
            (12, 18),
            (12, 19),
            (12, 20),
            (13, 8),
            (13, 12),
            (13, 14),
            (13, 17),
            (13, 18),
            (13, 19),
            (13, 20),
            (14, 8),
            (14, 9),
            (14, 10),
            (14, 11),
            (14, 12),
        ];

        result.sort();
        assert_eq!(expected, result);
    }
}
