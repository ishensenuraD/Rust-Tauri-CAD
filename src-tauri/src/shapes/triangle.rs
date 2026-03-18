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

        // Calculate bounding box from transformed points
        let bbox = self.get_bounding_box(points);
        
        // Find the actual triangle vertices from transformed points
        let (p1, p2, p3) = if points.len() >= 3 {
            (points[0].clone(), points[1].clone(), points[2].clone())
        } else {
            // Fallback to calculated positions if points are not available
            let half_base = base / 2.0;
            let half_height = height / 2.0;
            (
                Point { x: -half_base, y: half_height },
                Point { x: half_base, y: half_height },
                Point { x: 0.0, y: -half_height }
            )
        };

        // Base dimension (between p1 and p2)
        let base_midpoint = Point {
            x: (p1.x + p2.x) / 2.0,
            y: (p1.y + p2.y) / 2.0,
        };
        let base_direction = Point {
            x: p2.x - p1.x,
            y: p2.y - p1.y,
        };
        let base_length = (base_direction.x * base_direction.x + base_direction.y * base_direction.y).sqrt();
        let base_normal = Point {
            x: -base_direction.y / base_length,
            y: base_direction.x / base_length,
        };
        
        let base_start = Point {
            x: p1.x + base_normal.x * offset,
            y: p1.y + base_normal.y * offset,
        };
        let base_end = Point {
            x: p2.x + base_normal.x * offset,
            y: p2.y + base_normal.y * offset,
        };
        let base_label = Point {
            x: base_midpoint.x + base_normal.x * (offset + 15.0),
            y: base_midpoint.y + base_normal.y * (offset + 15.0),
        };

        // Height dimension (perpendicular to base)
        let height_direction = Point {
            x: base_midpoint.x - p3.x,
            y: base_midpoint.y - p3.y,
        };
        let height_length = (height_direction.x * height_direction.x + height_direction.y * height_direction.y).sqrt();
        let height_normal = Point {
            x: -height_direction.y / height_length,
            y: height_direction.x / height_length,
        };
        
        let height_start = Point {
            x: p3.x ,
            y: p3.y ,
        };
        let height_end = Point {
            x: base_midpoint.x ,
            y: base_midpoint.y ,
        };
        let height_label = Point {
            x: (p3.x + base_midpoint.x) / 2.0 + height_normal.x * (offset + 15.0),
            y: (p3.y + base_midpoint.y) / 2.0 + height_normal.y * (offset + 15.0),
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

    fn calculate_area(&self, parameters: &Value) -> f64 {
        let base = parameters["base"].as_f64().unwrap_or(100.0);
        let height = parameters["height"].as_f64().unwrap_or(80.0);
        0.5 * base * height
    }

    fn calculate_perimeter(&self, parameters: &Value) -> f64 {
        let base = parameters["base"].as_f64().unwrap_or(100.0);
        let height = parameters["height"].as_f64().unwrap_or(80.0);
        let _angle = parameters["angle"].as_f64().unwrap_or(60.0);
        
        // Calculate the two equal sides using Pythagorean theorem for isosceles triangle
        let half_base = base / 2.0;
        let side_length = (half_base * half_base + height * height).sqrt();
        
        base + 2.0 * side_length
    }
}
