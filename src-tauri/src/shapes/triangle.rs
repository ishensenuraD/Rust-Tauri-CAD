use crate::shapes::{BoundingBox, Dimension, Point, Shape};
use serde_json::Value;

pub struct Triangle;

impl Shape for Triangle {
    fn generate_points(&self, parameters: &Value) -> Vec<Point> {
        let base = parameters["base"].as_f64().unwrap_or(100.0);
        let height = parameters["height"].as_f64().unwrap_or(80.0);
        let angle = parameters["angle"].as_f64().unwrap_or(60.0);

        // Center the triangle by offsetting from (0, 0)
        let half_base = base / 2.0;
        let half_height = height / 2.0;

        // Calculate triangle vertices centered at origin
        let p1 = Point { x: -half_base, y: half_height }; // Top-left
        let p2 = Point { x: half_base, y: half_height };  // Top-right
        
        // Calculate third vertex based on angle (bottom point)
        let angle_rad = angle.to_radians();
        let p3_y = -half_height;
        
        // Adjust third vertex based on angle
        let angle_offset = (base / 2.0) * angle_rad.tan();
        let p3 = Point { 
            x: 0.0, 
            y: if angle < 90.0 { p3_y } else { p3_y + angle_offset }
        };

        vec![p1, p2, p3]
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
        let base = parameters["base"].as_f64().unwrap_or(100.0);
        let height = parameters["height"].as_f64().unwrap_or(80.0);
        let angle = parameters["angle"].as_f64().unwrap_or(60.0);
        let offset = 20.0;

        // Calculate bounding box for positioning
        let bbox = self.get_bounding_box(points);

        // Base dimension (bottom)
        let base_start = Point {
            x: bbox.min_x,
            y: bbox.max_y + offset,
        };
        let base_end = Point {
            x: bbox.max_x,
            y: bbox.max_y + offset,
        };
        let base_label = Point {
            x: (bbox.min_x + bbox.max_x) / 2.0,
            y: bbox.max_y + offset + 15.0,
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

        // Angle dimension (at top vertex)
        let angle_center = if points.len() >= 3 { points[2].clone() } else { Point { x: base / 2.0, y: height } };
        let angle_radius = 30.0;
        let angle_label = Point {
            x: angle_center.x + angle_radius + 10.0,
            y: angle_center.y - 10.0,
        };

        vec![
            Dimension {
                start_point: base_start,
                end_point: base_end,
                label_position: base_label,
                label: format!("{:.1}mm", base),
                offset,
            },
            Dimension {
                start_point: height_start,
                end_point: height_end,
                label_position: height_label,
                label: format!("{:.1}mm", height),
                offset,
            },
            Dimension {
                start_point: angle_center.clone(),
                end_point: Point {
                    x: angle_center.x + angle_radius,
                    y: angle_center.y,
                },
                label_position: angle_label,
                label: format!("{:.1}°", angle),
                offset: angle_radius,
            },
        ]
    }

    fn generate_svg_path(&self, points: &[Point]) -> String {
        if points.len() < 3 {
            return String::new();
        }

        format!(
            "M {} {} L {} {} L {} {} Z",
            points[0].x,
            points[0].y,
            points[1].x,
            points[1].y,
            points[2].x,
            points[2].y
        )
    }
}
