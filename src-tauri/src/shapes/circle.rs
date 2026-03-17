use crate::shapes::{BoundingBox, Dimension, Point, Shape};
use serde_json::Value;

pub struct Circle;

impl Shape for Circle {
    fn generate_points(&self, parameters: &Value) -> Vec<Point> {
        let radius = parameters["radius"].as_f64().unwrap_or(50.0);
        let _diameter = radius * 2.0;
        
        // Generate points around the circle for transformation
        let num_points = 36;
        let mut points = Vec::new();
        
        for i in 0..num_points {
            let angle = (i as f64 / num_points as f64) * 2.0 * std::f64::consts::PI;
            let x = radius + radius * angle.cos();
            let y = radius + radius * angle.sin();
            points.push(Point { x, y });
        }
        
        points
    }

    fn get_bounding_box(&self, points: &[Point]) -> BoundingBox {
        let radius = if points.is_empty() { 50.0 } else { 
            points[0].x // First point should be at (radius, 0) from center
        };
        let diameter = radius * 2.0;

        BoundingBox {
            min_x: 0.0,
            min_y: 0.0,
            max_x: diameter,
            max_y: diameter,
            width: diameter,
            height: diameter,
        }
    }

    fn calculate_dimensions(&self, points: &[Point], parameters: &Value) -> Vec<Dimension> {
        let radius = parameters["radius"].as_f64().unwrap_or(50.0);
        let diameter = radius * 2.0;
        let offset = 20.0;

        // Calculate bounding box for positioning
        let bbox = self.get_bounding_box(points);
        let center = Point {
            x: bbox.min_x + radius,
            y: bbox.min_y + radius,
        };

        // Diameter dimension (bottom)
        let diameter_start = Point {
            x: bbox.min_x,
            y: bbox.max_y + offset,
        };
        let diameter_end = Point {
            x: bbox.max_x,
            y: bbox.max_y + offset,
        };
        let diameter_label = Point {
            x: center.x,
            y: bbox.max_y + offset + 15.0,
        };

        // Radius dimension (right side)
        let radius_start = center.clone();
        let radius_end = Point {
            x: bbox.max_x,
            y: center.y,
        };
        let radius_label = Point {
            x: center.x + radius / 2.0 + 10.0,
            y: center.y - 10.0,
        };

        vec![
            Dimension {
                start_point: diameter_start,
                end_point: diameter_end,
                label_position: diameter_label,
                label: format!("⌀{:.1}mm", diameter),
                offset,
            },
            Dimension {
                start_point: radius_start,
                end_point: radius_end,
                label_position: radius_label,
                label: format!("R{:.1}mm", radius),
                offset,
            },
        ]
    }

    fn generate_svg_path(&self, points: &[Point]) -> String {
        if points.is_empty() {
            return String::new();
        }

        let radius = points[0].x; // First point should be at (radius, 0) from center

        // Generate circle element
        format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"2\"/>",
            radius, radius, radius
        )
    }
}
