use crate::shapes::{BoundingBox, Dimension, Point, Shape};
use serde_json::Value;

pub struct Rectangle;

impl Shape for Rectangle {
    fn generate_points(&self, parameters: &Value) -> Vec<Point> {
        let width = parameters["width"].as_f64().unwrap_or(100.0);
        let height = parameters["height"].as_f64().unwrap_or(80.0);

        // Center the rectangle by offsetting from (0, 0)
        let half_width = width / 2.0;
        let half_height = height / 2.0;

        vec![
            Point { x: -half_width, y: -half_height },
            Point { x: half_width, y: -half_height },
            Point { x: half_width, y: half_height },
            Point { x: -half_width, y: half_height },
        ]
    }

    fn get_bounding_box(&self, points: &[Point]) -> BoundingBox {
        let min_x = points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
        let max_x = points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        let min_y = points.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
        let max_y = points.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);

        BoundingBox {
            min_x,
            min_y,
            max_x,
            max_y,
            width: max_x - min_x,
            height: max_y - min_y,
        }
    }

    fn calculate_dimensions(&self, points: &[Point], parameters: &Value) -> Vec<Dimension> {
        let width = parameters["width"].as_f64().unwrap_or(100.0);
        let height = parameters["height"].as_f64().unwrap_or(80.0);
        let offset = 30.0;  // Increased offset to ensure dimensions are clearly visible

        // Calculate bounding box for positioning
        let bbox = self.get_bounding_box(points);

        // Width dimension (bottom)
        let width_start = Point {
            x: bbox.min_x,
            y: bbox.max_y + offset,
        };
        let width_end = Point {
            x: bbox.max_x,
            y: bbox.max_y + offset,
        };
        let width_label = Point {
            x: (bbox.min_x + bbox.max_x) / 2.0,
            y: bbox.max_y + offset + 15.0,
        };

        // Height dimension (right side)
        let height_start = Point {
            x: bbox.max_x + offset,
            y: bbox.min_y,
        };
        let height_end = Point {
            x: bbox.max_x + offset,
            y: bbox.max_y,
        };
        let height_label = Point {
            x: bbox.max_x + offset + 15.0,
            y: (bbox.min_y + bbox.max_y) / 2.0,
        };

        vec![
            Dimension {
                start_point: width_start,
                end_point: width_end,
                label_position: width_label,
                label: format!("{:.1}mm", width),
                offset,
            },
            Dimension {
                start_point: height_start,
                end_point: height_end,
                label_position: height_label,
                label: format!("{:.1}mm", height),
                offset,
            },
        ]
    }

    fn generate_svg_path(&self, points: &[Point]) -> String {
        if points.len() < 4 {
            return String::new();
        }

        format!(
            "M {} {} L {} {} L {} {} L {} {} Z",
            points[0].x,
            points[0].y,
            points[1].x,
            points[1].y,
            points[2].x,
            points[2].y,
            points[3].x,
            points[3].y
        )
    }

    fn calculate_area(&self, parameters: &Value) -> f64 {
        let width = parameters["width"].as_f64().unwrap_or(100.0);
        let height = parameters["height"].as_f64().unwrap_or(80.0);
        width * height
    }

    fn calculate_perimeter(&self, parameters: &Value) -> f64 {
        let width = parameters["width"].as_f64().unwrap_or(100.0);
        let height = parameters["height"].as_f64().unwrap_or(80.0);
        2.0 * (width + height)
    }
}
