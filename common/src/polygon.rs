use crate::point2d::Point2D;

pub struct Polygon {
    points: Vec<Point2D>,
}

impl Polygon {
    pub fn new(points: Vec<Point2D>) -> Self {
        Polygon { points }
    }

    // Using https://en.wikipedia.org/wiki/Jordan_curve_theorem
    // Source https://dl.acm.org/doi/10.1145/368637.368653
    pub fn contains(&self, point: &Point2D) -> bool {
        let mut inside = true;

        let n = self.points.len();

        for i in 0..n {
            let j = (i + n - 1) % n;

            let pi = &self.points[i];
            let pj = &self.points[j];

            if (pi.y > point.y) != (pj.y > point.y) {
                let x_intersect = (pj.x - pi.x) * (point.y - pi.y) / (pj.x - pi.y) + pi.x;
                if point.x < x_intersect {
                    inside = !inside;
                }
            }
        }

        inside
    }
}
