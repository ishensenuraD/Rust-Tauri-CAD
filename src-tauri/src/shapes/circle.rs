use crate::shapes::{BoundingBox, Dimension, Point, Shape};
use serde_json::Value;

pub struct Circle;

impl Shape for Circle {
    fn generate_points(&self, parameters: &Value) -> Vec<Point> {
        let radius = parameters["radius"].as_f64().unwrap_or(50.0);
        
        // Generate points around the circle for transformation (centered at origin)
        let num_points = 36;
        let mut points = Vec::new();
        
        for i in 0..num_points {
            let angle = (i as f64 / num_points as f64) * 2.0 * std::f64::consts::PI;
            let x = radius * angle.cos();
            let y = radius * angle.sin();
            points.push(Point { x, y });
        }
        
        points
    }

    fn get_bounding_box(&self, points: &[Point]) -> BoundingBox {
        let radius = if points.is_empty() { 50.0 } else { 
            points[0].x.abs().max(points[0].y.abs()) // Radius from centered points
        };

        BoundingBox {
            min_x: -radius,
            min_y: -radius,
            max_x: radius,
            max_y: radius,
            width: radius * 2.0,
            height: radius * 2.0,
        }
    }

    fn calculate_dimensions(&self, points: &[Point], parameters: &Value) -> Vec<Dimension> {
        let radius = parameters["radius"].as_f64().unwrap_or(50.0);
        let diameter = radius * 2.0;
        let offset = 15.0; // Reduced offset for better center alignment

        // Calculate bounding box for positioning
        let bbox = self.get_bounding_box(points);
        let center = Point { x: 0.0, y: 0.0 }; // Center at origin

        // Diameter dimension (horizontal, spanning full width)
        // Set measurement points at left and right edges of circle
        let diameter_start = Point {
            x: center.x - radius,
            y: center.y,
        };
        let diameter_end = Point {
            x: center.x + radius,
            y: center.y,
        };
        let diameter_label = Point {
            x: center.x , // Position label to the right of the circle
            y: center.y + 40.0, // Keep label aligned with circle center
        };

        vec![
            Dimension {
                start_point: diameter_start,
                end_point: diameter_end,
                label_position: diameter_label,
                label: format!("⌀{:.1}mm", diameter),
                offset,
            },
        ]
    }

    fn generate_svg_path(&self, points: &[Point]) -> String {
        if points.is_empty() {
            return String::new();
        }

        let radius = points[0].x; // First point should be at (radius, 0) from center

        // Generate circle element (centered at origin)
        format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"2\"/>",
            0.0, 0.0, radius
        )
    }

    fn calculate_area(&self, parameters: &Value) -> f64 {
        let radius = parameters["radius"].as_f64().unwrap_or(50.0);
        std::f64::consts::PI * radius * radius
    }

    fn calculate_perimeter(&self, parameters: &Value) -> f64 {
        let radius = parameters["radius"].as_f64().unwrap_or(50.0);
        2.0 * std::f64::consts::PI * radius
    }
}
