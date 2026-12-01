use crate::point2d::Point2D;

pub struct Line2D {
    start: Point2D,
    end: Point2D,
}

impl Line2D {
    pub fn new(start: Point2D, end: Point2D) -> Self {
        Line2D { start, end }
    }

    pub fn intersects(&self, other: &Line2D) -> bool {
        let d1 = (self.end.x - self.start.x) * (other.start.y - self.start.y)
            - (self.end.y - self.start.y) * (other.start.x - self.start.x);
        let d2 = (self.end.x - self.start.x) * (other.end.y - self.start.y)
            - (self.end.y - self.start.y) * (other.end.x - self.start.x);
        let d3 = (other.end.x - other.start.x) * (self.start.y - other.start.y)
            - (other.end.y - other.start.y) * (self.start.x - other.start.x);
        let d4 = (other.end.x - other.start.x) * (self.end.y - other.start.y)
            - (other.end.y - other.start.y) * (self.end.x - other.start.x);

        ((d1 > 0 && d2 < 0) || (d1 < 0 && d2 > 0)) && ((d3 > 0 && d4 < 0) || (d3 < 0 && d4 > 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(x1: isize, y1: isize, x2: isize, y2: isize) -> Line2D {
        Line2D::new(Point2D::new(x1, y1), Point2D::new(x2, y2))
    }

    #[test]
    fn crossing_lines_intersect() {
        assert!(line(0, 0, 4, 4).intersects(&line(0, 4, 4, 0)));
    }

    #[test]
    fn parallel_lines_do_not_intersect() {
        assert!(!line(0, 0, 4, 0).intersects(&line(0, 1, 4, 1)));
    }

    #[test]
    fn lines_that_only_touch_do_not_intersect() {
        assert!(!line(0, 0, 4, 0).intersects(&line(4, 0, 4, 4)));
    }

    #[test]
    fn separate_lines_do_not_intersect() {
        assert!(!line(0, 0, 1, 1).intersects(&line(3, 0, 4, -1)));
    }
}
