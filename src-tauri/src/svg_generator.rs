use crate::dimensions::DimensionRenderer;
use crate::shapes::{apply_transformations, BoundingBox, Point, Shape, ShapeData};
use crate::shapes::{rectangle::Rectangle, circle::Circle, triangle::Triangle, lshape::LShape, trapezoid::Trapezoid};

pub struct SvgGenerator;

impl SvgGenerator {
    pub fn generate_shape_svg(shape_data: &ShapeData, include_dimensions: bool, show_grid: bool) -> Result<String, String> {
        // Get shape instance
        let shape = Self::get_shape(&shape_data.shape_type)?;
        
        // Generate original points
        let original_points = shape.generate_points(&shape_data.parameters);
        
        // Calculate center for transformations
        let bbox = shape.get_bounding_box(&original_points);
        let center = Point {
            x: bbox.min_x + bbox.width / 2.0,
            y: bbox.min_y + bbox.height / 2.0,
        };
        
        // Apply transformations
        let transformed_points = apply_transformations(
            &original_points,
            shape_data.rotation,
            shape_data.flip_x,
            shape_data.flip_y,
            &center,
        );
        
        // Calculate dimensions from transformed points if requested
        let dimensions = if include_dimensions {
            shape.calculate_dimensions(&transformed_points, &shape_data.parameters)
        } else {
            Vec::new()
        };
        
        // Calculate enhanced viewBox
        let enhanced_bbox = Self::calculate_enhanced_view_box(&transformed_points, &dimensions);
        
        // Generate SVG
        Self::build_svg(&transformed_points, &dimensions, &enhanced_bbox, &shape_data.shape_type, shape_data, show_grid)
    }
    
    fn get_shape(shape_type: &str) -> Result<Box<dyn Shape>, String> {
        match shape_type {
            "rectangle" => Ok(Box::new(Rectangle)),
            "circle" => Ok(Box::new(Circle)),
            "triangle" => Ok(Box::new(Triangle)),
            "lshape" => Ok(Box::new(LShape)),
            "trapezoid" => Ok(Box::new(Trapezoid)),
            _ => Err(format!("Unknown shape type: {}", shape_type)),
        }
    }
    
    fn calculate_enhanced_view_box(points: &[Point], dimensions: &[crate::shapes::Dimension]) -> BoundingBox {
        // Start with shape bounding box
        let mut min_x = points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
        let mut max_x = points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        let mut min_y = points.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
        let mut max_y = points.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
        
        // Include dimension extents
        for dimension in dimensions {
            min_x = min_x.min(dimension.start_point.x).min(dimension.end_point.x);
            max_x = max_x.max(dimension.start_point.x).max(dimension.end_point.x);
            min_y = min_y.min(dimension.start_point.y).min(dimension.end_point.y);
            max_y = max_y.max(dimension.start_point.y).max(dimension.end_point.y);
            
            // Include label positions
            min_x = min_x.min(dimension.label_position.x - 20.0);
            max_x = max_x.max(dimension.label_position.x + 20.0);
            min_y = min_y.min(dimension.label_position.y - 10.0);
            max_y = max_y.max(dimension.label_position.y + 10.0);
        }
        
        // Add padding
        let padding = 20.0;
        min_x -= padding;
        max_x += padding;
        min_y -= padding;
        max_y += padding;
        
        BoundingBox {
            min_x,
            min_y,
            max_x,
            max_y,
            width: max_x - min_x,
            height: max_y - min_y,
        }
    }
    
    fn build_svg(
        points: &[Point],
        dimensions: &[crate::shapes::Dimension],
        bbox: &BoundingBox,
        shape_type: &str,
        shape_data: &ShapeData,
        show_grid: bool,
    ) -> Result<String, String> {
        let mut svg_content = String::new();
        
        // Add grid background
        if show_grid {
            svg_content.push_str(&Self::create_grid_svg(bbox));
        }
        
        // Add shape path
        if shape_type == "circle" {
            // Special handling for circle - get radius from parameters
            if let Some(radius) = shape_data.parameters.get("radius").and_then(|v| v.as_f64()) {
                svg_content.push_str(&format!(
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"2\"/>",
                    radius, radius, radius
                ));
            }
        } else {
            let path_data = Self::generate_path_from_points(points);
            svg_content.push_str(&format!(
                "<path d=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"2\"/>",
                path_data
            ));
        }
        
        // Add dimensions
        for dimension in dimensions {
            svg_content.push_str(&DimensionRenderer::create_dimension_line_svg(dimension));
        }
        
        // Wrap in SVG element
        let svg = format!(
            r#"<svg width="100%" height="100%" viewBox="{} {} {} {} xmlns="http://www.w3.org/2000/svg">
                {}
            </svg>"#,
            bbox.min_x, bbox.min_y, bbox.width, bbox.height, svg_content
        );
        
        Ok(svg)
    }
    
    fn generate_path_from_points(points: &[Point]) -> String {
        if points.is_empty() {
            return String::new();
        }
        
        let mut path = format!("M {} {}", points[0].x, points[0].y);
        for point in points.iter().skip(1) {
            path = format!("{} L {} {}", path, point.x, point.y);
        }
        path = format!("{} Z", path);
        path
    }
    
    fn create_grid_svg(bbox: &BoundingBox) -> String {
        let mut grid = String::new();
        let grid_size = 50.0;
        
        // Calculate grid bounds relative to viewBox
        let grid_start_x = (bbox.min_x / grid_size).floor() * grid_size;
        let grid_start_y = (bbox.min_y / grid_size).floor() * grid_size;
        let grid_end_x = (bbox.max_x / grid_size).ceil() * grid_size;
        let grid_end_y = (bbox.max_y / grid_size).ceil() * grid_size;
        
        // Vertical lines
        let mut x = grid_start_x;
        while x <= grid_end_x {
            grid.push_str(&format!(
                "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#dbeafe\" stroke-width=\"1\" opacity=\"0.3\"/>",
                x, bbox.min_y, x, bbox.max_y
            ));
            x += grid_size;
        }
        
        // Horizontal lines
        let mut y = grid_start_y;
        while y <= grid_end_y {
            grid.push_str(&format!(
                "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#dbeafe\" stroke-width=\"1\" opacity=\"0.3\"/>",
                bbox.min_x, y, bbox.max_x, y
            ));
            y += grid_size;
        }
        
        grid
    }
    
    pub fn get_shape_bounding_box(shape_data: &ShapeData) -> Result<BoundingBox, String> {
        let shape = Self::get_shape(&shape_data.shape_type)?;
        
        // Generate original points
        let original_points = shape.generate_points(&shape_data.parameters);
        
        // Calculate center for transformations
        let bbox = shape.get_bounding_box(&original_points);
        let center = Point {
            x: bbox.min_x + bbox.width / 2.0,
            y: bbox.min_y + bbox.height / 2.0,
        };
        
        // Apply transformations
        let transformed_points = apply_transformations(
            &original_points,
            shape_data.rotation,
            shape_data.flip_x,
            shape_data.flip_y,
            &center,
        );
        
        Ok(shape.get_bounding_box(&transformed_points))
    }
}
