pub type Coord = i32;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Direction {
    Right = 0,
    Left = 1,
    Up = 2,
    Down = 3,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MirrorType {
    Forward,  // '/'
    Backward, // '\'
}

pub fn reflect(dir: Direction, mirror: MirrorType) -> Direction {
    match (dir, mirror) {
        (Direction::Right, MirrorType::Forward) => Direction::Up,
        (Direction::Up, MirrorType::Forward) => Direction::Right,
        (Direction::Left, MirrorType::Forward) => Direction::Down,
        (Direction::Down, MirrorType::Forward) => Direction::Left,
        (Direction::Right, MirrorType::Backward) => Direction::Down,
        (Direction::Down, MirrorType::Backward) => Direction::Right,
        (Direction::Left, MirrorType::Backward) => Direction::Up,
        (Direction::Up, MirrorType::Backward) => Direction::Left,
    }
}
