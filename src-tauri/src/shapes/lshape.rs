use crate::shapes::{BoundingBox, Dimension, Point, Shape};
use serde_json::Value;

pub struct LShape;

impl Shape for LShape {
    fn generate_points(&self, parameters: &Value) -> Vec<Point> {
        let outer_width = parameters["outerWidth"].as_f64().unwrap_or(120.0);
        let outer_height = parameters["outerHeight"].as_f64().unwrap_or(80.0);
        let inner_width = parameters["innerWidth"].as_f64().unwrap_or(40.0);
        let inner_height = parameters["innerHeight"].as_f64().unwrap_or(40.0);

        // Center the L-shape by offsetting from (0, 0)
        let half_outer_width = outer_width / 2.0;
        let half_outer_height = outer_height / 2.0;

        // L-shape vertices (clockwise from bottom-left) centered at origin
        vec![
            Point { x: -half_outer_width, y: -half_outer_height },                    // Bottom-left
            Point { x: half_outer_width, y: -half_outer_height },                     // Bottom-right
            Point { x: half_outer_width, y: -half_outer_height + inner_height },       // Inner corner bottom
            Point { x: -half_outer_width + inner_width, y: -half_outer_height + inner_height }, // Inner corner top
            Point { x: -half_outer_width + inner_width, y: half_outer_height },        // Inner corner left
            Point { x: -half_outer_width, y: half_outer_height },                     // Top-left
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
        let outer_width = parameters["outerWidth"].as_f64().unwrap_or(120.0);
        let outer_height = parameters["outerHeight"].as_f64().unwrap_or(80.0);
        let inner_width = parameters["innerWidth"].as_f64().unwrap_or(40.0);
        let inner_height = parameters["innerHeight"].as_f64().unwrap_or(40.0);
        let offset = 20.0;

        // Calculate bounding box for positioning
        let bbox = self.get_bounding_box(points);

        // Overall width dimension (bottom)
        let overall_width_start = Point {
            x: bbox.min_x,
            y: bbox.max_y + offset,
        };
        let overall_width_end = Point {
            x: bbox.max_x,
            y: bbox.max_y + offset,
        };
        let overall_width_label = Point {
            x: (bbox.min_x + bbox.max_x) / 2.0,
            y: bbox.max_y + offset + 15.0,
        };

        // Overall height dimension (left side)
        let overall_height_start = Point {
            x: bbox.min_x - offset,
            y: bbox.min_y,
        };
        let overall_height_end = Point {
            x: bbox.min_x - offset,
            y: bbox.max_y,
        };
        let overall_height_label = Point {
            x: bbox.min_x - offset - 15.0,
            y: (bbox.min_y + bbox.max_y) / 2.0,
        };

        // Inner width dimension (horizontal cut) - positioned at the inner corner
        let inner_width_start = Point {
            x: points[3].x, // Inner corner top-left x
            y: points[3].y + offset, // Above the inner corner
        };
        let inner_width_end = Point {
            x: points[2].x, // Inner corner bottom-right x  
            y: points[2].y + offset, // Above the inner corner
        };
        let inner_width_label = Point {
            x: (points[3].x + points[2].x) / 2.0,
            y: points[3].y + offset + 15.0,
        };

        // Inner height dimension (vertical cut) - positioned at the inner corner
        let inner_height_start = Point {
            x: points[3].x + offset, // Right of the inner corner
            y: points[3].y, // Inner corner top-left y
        };
        let inner_height_end = Point {
            x: points[4].x + offset, // Right of the inner corner
            y: points[4].y, // Inner corner bottom-left y
        };
        let inner_height_label = Point {
            x: points[3].x + offset + 15.0,
            y: (points[3].y + points[4].y) / 2.0,
        };

        vec![
            Dimension {
                start_point: overall_width_start,
                end_point: overall_width_end,
                label_position: overall_width_label,
                label: format!("{:.1}mm", outer_width),
                offset,
            },
            Dimension {
                start_point: overall_height_start,
                end_point: overall_height_end,
                label_position: overall_height_label,
                label: format!("{:.1}mm", outer_height),
                offset,
            },
            Dimension {
                start_point: inner_width_start,
                end_point: inner_width_end,
                label_position: inner_width_label,
                label: format!("{:.1}mm", outer_width - inner_width),
                offset,
            },
            Dimension {
                start_point: inner_height_start,
                end_point: inner_height_end,
                label_position: inner_height_label,
                label: format!("{:.1}mm", outer_height - inner_height),
                offset,
            },
        ]
    }

    fn generate_svg_path(&self, points: &[Point]) -> String {
        if points.len() < 6 {
            return String::new();
        }

        let mut path = format!("M {} {}", points[0].x, points[0].y);
        for i in 1..points.len() {
            path = format!("{} L {} {}", path, points[i].x, points[i].y);
        }
        path = format!("{} Z", path);
        path
    }

    fn calculate_area(&self, parameters: &Value) -> f64 {
        let outer_width = parameters["outerWidth"].as_f64().unwrap_or(120.0);
        let outer_height = parameters["outerHeight"].as_f64().unwrap_or(80.0);
        let inner_width = parameters["innerWidth"].as_f64().unwrap_or(40.0);
        let inner_height = parameters["innerHeight"].as_f64().unwrap_or(40.0);
        
        // L-shape area = outer rectangle area - inner cutout area
        let outer_area = outer_width * outer_height;
        let inner_area = (outer_width - inner_width) * (outer_height - inner_height);
        outer_area - inner_area
    }

    fn calculate_perimeter(&self, parameters: &Value) -> f64 {
        let outer_width = parameters["outerWidth"].as_f64().unwrap_or(120.0);
        let outer_height = parameters["outerHeight"].as_f64().unwrap_or(80.0);
        let inner_width = parameters["innerWidth"].as_f64().unwrap_or(40.0);
        let inner_height = parameters["innerHeight"].as_f64().unwrap_or(40.0);
        
        // L-shape perimeter = sum of all external edges
        let horizontal_edges = outer_width + (outer_height - inner_height);
        let vertical_edges = outer_height + (outer_width - inner_width);
        horizontal_edges + vertical_edges
    }
}
