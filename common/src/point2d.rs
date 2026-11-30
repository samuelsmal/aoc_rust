#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct Point2D {
    pub x: isize,
    pub y: isize,
}

impl Point2D {
    pub fn new(x: isize, y: isize) -> Self {
        Point2D { x, y }
    }
}

impl From<&str> for Point2D {
    fn from(s: &str) -> Self {
        let coords: Vec<isize> = s
            .split(',')
            .map(|part| part.trim().parse().unwrap())
            .collect();
        Point2D {
            x: coords[0],
            y: coords[1],
        }
    }
}
