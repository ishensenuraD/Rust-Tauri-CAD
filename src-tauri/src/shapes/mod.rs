pub mod rectangle;
pub mod circle;
pub mod triangle;
pub mod lshape;
pub mod trapezoid;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundingBox {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dimension {
    pub start_point: Point,
    pub end_point: Point,
    pub label_position: Point,
    pub label: String,
    pub offset: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShapeData {
    pub shape_type: String,
    pub parameters: serde_json::Value,
    pub rotation: f64,
    pub flip_x: bool,
    pub flip_y: bool,
}

pub trait Shape {
    fn generate_points(&self, parameters: &serde_json::Value) -> Vec<Point>;
    fn get_bounding_box(&self, points: &[Point]) -> BoundingBox;
    fn calculate_dimensions(&self, points: &[Point], parameters: &serde_json::Value) -> Vec<Dimension>;
    fn generate_svg_path(&self, points: &[Point]) -> String;
    fn calculate_area(&self, parameters: &serde_json::Value) -> f64;
    fn calculate_perimeter(&self, parameters: &serde_json::Value) -> f64;
}

pub fn apply_transformations(
    points: &[Point],
    rotation: f64,
    flip_x: bool,
    flip_y: bool,
    center: &Point,
) -> Vec<Point> {
    let radians = rotation.to_radians();
    let cos = radians.cos();
    let sin = radians.sin();

    points
        .iter()
        .map(|point| {
            let mut x = point.x - center.x;
            let mut y = point.y - center.y;

            // Apply rotation
            let rotated_x = x * cos - y * sin;
            let rotated_y = x * sin + y * cos;
            x = rotated_x;
            y = rotated_y;

            // Apply horizontal flip
            if flip_x {
                x = -x;
            }

            // Apply vertical flip
            if flip_y {
                y = -y;
            }

            Point {
                x: x + center.x,
                y: y + center.y,
            }
        })
        .collect()
}
