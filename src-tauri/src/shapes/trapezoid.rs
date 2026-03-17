use crate::shapes::{BoundingBox, Dimension, Point, Shape};
use serde_json::Value;

pub struct Trapezoid;

impl Shape for Trapezoid {
    fn generate_points(&self, parameters: &Value) -> Vec<Point> {
        let top_width = parameters["topWidth"].as_f64().unwrap_or(80.0);
        let bottom_width = parameters["bottomWidth"].as_f64().unwrap_or(120.0);
        let height = parameters["height"].as_f64().unwrap_or(60.0);

        // Center the trapezoid by offsetting from (0, 0)
        let half_height = height / 2.0;
        let half_bottom_width = bottom_width / 2.0;

        // Calculate horizontal offset for top width (centered)
        let offset = (bottom_width - top_width) / 2.0;

        // Trapezoid vertices (clockwise from bottom-left) centered at origin
        vec![
            Point { x: -half_bottom_width, y: -half_height },                           // Bottom-left
            Point { x: half_bottom_width, y: -half_height },                           // Bottom-right
            Point { x: -half_bottom_width + offset + top_width, y: half_height },        // Top-right
            Point { x: -half_bottom_width + offset, y: half_height },                   // Top-left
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
        let top_width = parameters["topWidth"].as_f64().unwrap_or(80.0);
        let bottom_width = parameters["bottomWidth"].as_f64().unwrap_or(120.0);
        let height = parameters["height"].as_f64().unwrap_or(60.0);
        let offset = 20.0;

        // Calculate bounding box for positioning
        let bbox = self.get_bounding_box(points);
        let horizontal_offset = (bottom_width - top_width) / 2.0;

        // Bottom width dimension
        let bottom_width_start = Point {
            x: bbox.min_x,
            y: bbox.max_y + offset,
        };
        let bottom_width_end = Point {
            x: bbox.max_x,
            y: bbox.max_y + offset,
        };
        let bottom_width_label = Point {
            x: (bbox.min_x + bbox.max_x) / 2.0,
            y: bbox.max_y + offset + 15.0,
        };

        // Top width dimension
        let top_width_start = Point {
            x: horizontal_offset,
            y: bbox.min_y - offset,
        };
        let top_width_end = Point {
            x: horizontal_offset + top_width,
            y: bbox.min_y - offset,
        };
        let top_width_label = Point {
            x: horizontal_offset + top_width / 2.0,
            y: bbox.min_y - offset - 15.0,
        };

        // Height dimension (left side)
        let height_start = Point {
            x: bbox.min_x - offset,
            y: bbox.min_y,
        };
        let height_end = Point {
            x: bbox.min_x - offset,
            y: bbox.max_y,
        };
        let height_label = Point {
            x: bbox.min_x - offset - 15.0,
            y: (bbox.min_y + bbox.max_y) / 2.0,
        };

        vec![
            Dimension {
                start_point: bottom_width_start,
                end_point: bottom_width_end,
                label_position: bottom_width_label,
                label: format!("{:.1}mm", bottom_width),
                offset,
            },
            Dimension {
                start_point: top_width_start,
                end_point: top_width_end,
                label_position: top_width_label,
                label: format!("{:.1}mm", top_width),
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
}
