use crate::dimensions::DimensionRenderer;
use crate::shapes::{apply_transformations, BoundingBox, Point, Shape, ShapeData};
use crate::shapes::{rectangle::Rectangle, circle::Circle, triangle::Triangle, lshape::LShape, trapezoid::Trapezoid};
use log::{debug, info, warn};

pub struct SvgGenerator;

impl SvgGenerator {
    pub fn generate_shape_svg(shape_data: &ShapeData, include_dimensions: bool, show_grid: bool) -> Result<String, String> {
        info!("🎨 SVG Generation Started: shape_type={}, include_dimensions={}, show_grid={}", 
              shape_data.shape_type, include_dimensions, show_grid);
        debug!("📊 Shape Parameters: {:?}", shape_data.parameters);
        debug!("🔄 Transformations: rotation={}, flip_x={}, flip_y={}", 
               shape_data.rotation, shape_data.flip_x, shape_data.flip_y);
        
        // Get shape instance
        let shape = Self::get_shape(&shape_data.shape_type)?;
        debug!("✅ Shape instance created for type: {}", shape_data.shape_type);
        
        // Generate original points
        let original_points = shape.generate_points(&shape_data.parameters);
        debug!("📍 Original points generated: {} points", original_points.len());
        for (i, point) in original_points.iter().enumerate() {
            debug!("  Point {}: ({}, {})", i, point.x, point.y);
        }
        
        // Calculate center for transformations
        let bbox = shape.get_bounding_box(&original_points);
        let center = Point {
            x: bbox.min_x + bbox.width / 2.0,
            y: bbox.min_y + bbox.height / 2.0,
        };
        debug!("🎯 Center calculated: ({}, {})", center.x, center.y);
        debug!("📦 Original bounding box: min=({}, {}), size=({}, {})", 
               bbox.min_x, bbox.min_y, bbox.width, bbox.height);
        
        // Calculate dimensions from original points if requested
        let original_dimensions = if include_dimensions {
            let dims = shape.calculate_dimensions(&original_points, &shape_data.parameters);
            debug!("📏 Original dimensions calculated: {} dimension lines", dims.len());
            for (i, dim) in dims.iter().enumerate() {
                debug!("  Original Dimension {}: start=({}, {}), end=({}, {}), label_pos=({}, {})", 
                       i, dim.start_point.x, dim.start_point.y, 
                       dim.end_point.x, dim.end_point.y,
                       dim.label_position.x, dim.label_position.y);
            }
            dims
        } else {
            debug!("📏 Dimensions disabled");
            Vec::new()
        };
        
        // Apply transformations to both shape points and dimensions
        let transformed_points = apply_transformations(
            &original_points,
            shape_data.rotation,
            shape_data.flip_x,
            shape_data.flip_y,
            &center,
        );
        debug!("🔄 Transformations applied to shape points");
        for (i, point) in transformed_points.iter().enumerate() {
            debug!("  Transformed Point {}: ({}, {})", i, point.x, point.y);
        }
        
        // Apply transformations to dimension points and label positions
        let transformed_dimensions = if include_dimensions {
            let mut transformed_dims = Vec::new();
            for dim in original_dimensions.iter() {
                // Transform start point
                let transformed_start = Self::apply_single_point_transformation(
                    &dim.start_point,
                    shape_data.rotation,
                    shape_data.flip_x,
                    shape_data.flip_y,
                    &center,
                );
                
                // Transform end point  
                let transformed_end = Self::apply_single_point_transformation(
                    &dim.end_point,
                    shape_data.rotation,
                    shape_data.flip_x,
                    shape_data.flip_y,
                    &center,
                );
                
                // Transform label position
                let transformed_label = Self::apply_single_point_transformation(
                    &dim.label_position,
                    shape_data.rotation,
                    shape_data.flip_x,
                    shape_data.flip_y,
                    &center,
                );
                
                transformed_dims.push(crate::shapes::Dimension {
                    start_point: transformed_start,
                    end_point: transformed_end,
                    label_position: transformed_label,
                    label: dim.label.clone(),
                    offset: dim.offset,
                });
            }
            debug!("📏 Transformations applied to {} dimensions", transformed_dims.len());
            transformed_dims
        } else {
            Vec::new()
        };
        
        // Calculate enhanced viewBox
        let enhanced_bbox = Self::calculate_enhanced_view_box(&transformed_points, &transformed_dimensions);
        debug!("🖼️ Enhanced viewBox: min=({}, {}), size=({}, {})", 
               enhanced_bbox.min_x, enhanced_bbox.min_y, enhanced_bbox.width, enhanced_bbox.height);
        
        // Generate SVG
        let svg = Self::build_svg(&transformed_points, &transformed_dimensions, &enhanced_bbox, 
                                 &shape_data.shape_type, shape_data, show_grid)?;
        info!("✅ SVG Generation Completed successfully");
        Ok(svg)
    }
    
    fn get_shape(shape_type: &str) -> Result<Box<dyn Shape>, String> {
        debug!("🔍 Getting shape instance for type: {}", shape_type);
        match shape_type {
            "rectangle" => {
                debug!("✅ Rectangle shape created");
                Ok(Box::new(Rectangle))
            },
            "circle" => {
                debug!("✅ Circle shape created");
                Ok(Box::new(Circle))
            },
            "triangle" => {
                debug!("✅ Triangle shape created");
                Ok(Box::new(Triangle))
            },
            "lshape" => {
                debug!("✅ L-Shape created");
                Ok(Box::new(LShape))
            },
            "trapezoid" => {
                debug!("✅ Trapezoid shape created");
                Ok(Box::new(Trapezoid))
            },
            _ => {
                warn!("❌ Unknown shape type: {}", shape_type);
                Err(format!("Unknown shape type: {}", shape_type))
            },
        }
    }
    
    fn calculate_enhanced_view_box(points: &[Point], dimensions: &[crate::shapes::Dimension]) -> BoundingBox {
        debug!("🖼️ Calculating enhanced viewBox with {} points and {} dimensions", 
               points.len(), dimensions.len());
        
        // Start with fixed canvas area for grid - increased size
        let canvas_size: f64 = 1000.0;
        let mut min_x: f64 = -canvas_size / 2.0;
        let mut max_x: f64 = canvas_size / 2.0;
        let mut min_y: f64 = -canvas_size / 2.0;
        let mut max_y: f64 = canvas_size / 2.0;
        debug!("📐 Initial canvas bounds: min=({}, {}), max=({}, {})", min_x, min_y, max_x, max_y);
        
        // Include shape bounds
        let shape_min_x = points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
        let shape_max_x = points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        let shape_min_y = points.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
        let shape_max_y = points.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
        
        min_x = min_x.min(shape_min_x);
        max_x = max_x.max(shape_max_x);
        min_y = min_y.min(shape_min_y);
        max_y = max_y.max(shape_max_y);
        
        debug!("📍 Shape bounds: min=({}, {}), max=({}, {})", shape_min_x, shape_min_y, shape_max_x, shape_max_y);
        debug!("📐 After including shape: min=({}, {}), max=({}, {})", min_x, min_y, max_x, max_y);
        
        // Include dimension extents
        for (i, dimension) in dimensions.iter().enumerate() {
            min_x = min_x.min(dimension.start_point.x).min(dimension.end_point.x);
            max_x = max_x.max(dimension.start_point.x).max(dimension.end_point.x);
            min_y = min_y.min(dimension.start_point.y).min(dimension.end_point.y);
            max_y = max_y.max(dimension.start_point.y).max(dimension.end_point.y);
            
            // Include label positions
            min_x = min_x.min(dimension.label_position.x - 20.0);
            max_x = max_x.max(dimension.label_position.x + 20.0);
            min_y = min_y.min(dimension.label_position.y - 10.0);
            max_y = max_y.max(dimension.label_position.y + 10.0);
            
            debug!("📏 Dimension {} bounds included: min=({}, {}), max=({}, {})", 
                   i, min_x, min_y, max_x, max_y);
        }
        
        // Add padding
        let padding: f64 = 20.0;
        min_x -= padding;
        max_x += padding;
        min_y -= padding;
        max_y += padding;
        
        debug!("📦 Final viewBox with padding: min=({}, {}), size=({}, {})", 
               min_x, min_y, max_x - min_x, max_y - min_y);
        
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
        debug!("🔨 Building SVG: shape_type={}, show_grid={}, dimensions_count={}", 
               shape_type, show_grid, dimensions.len());
        
        let mut svg_content = String::new();
        
        // Add grid background
        if show_grid {
            debug!("📏 Adding grid background");
            svg_content.push_str(&Self::create_grid_svg(bbox));
        } else {
            debug!("📏 Grid disabled");
        }
        
        // Add shape path
        if shape_type == "circle" {
            debug!("⭕ Creating circle shape");
            // Special handling for circle - get radius from parameters
            if let Some(radius) = shape_data.parameters.get("radius").and_then(|v| v.as_f64()) {
                let circle_svg = format!(
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"2\"/>",
                    0.0, 0.0, radius
                );
                debug!("⭕ Circle SVG: {}", circle_svg);
                svg_content.push_str(&circle_svg);
            } else {
                warn!("❌ Circle radius not found in parameters");
            }
        } else {
            debug!("📈 Creating path shape for type: {}", shape_type);
            let path_data = Self::generate_path_from_points(points);
            debug!("📈 Path data: {}", path_data);
            let path_svg = format!(
                "<path d=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"2\"/>",
                path_data
            );
            svg_content.push_str(&path_svg);
        }
        
        // Add dimensions
        debug!("📏 Adding {} dimension lines", dimensions.len());
        for (i, dimension) in dimensions.iter().enumerate() {
            let dim_svg = DimensionRenderer::create_dimension_line_svg(dimension);
            debug!("📏 Dimension {} SVG added", i);
            svg_content.push_str(&dim_svg);
        }
        
        // Wrap in SVG element
        let svg = format!(
            r#"<svg width="100%" height="100%" viewBox="{} {} {} {}" xmlns="http://www.w3.org/2000/svg">
                {}
            </svg>"#,
            bbox.min_x, bbox.min_y, bbox.width, bbox.height, svg_content
        );
        
        debug!("🎨 Final SVG viewBox: {} {} {} {}", bbox.min_x, bbox.min_y, bbox.width, bbox.height);
        debug!("🎨 SVG content length: {} characters", svg.len());
        
        Ok(svg)
    }
    
    fn generate_path_from_points(points: &[Point]) -> String {
        debug!("📍 Generating path from {} points", points.len());
        
        if points.is_empty() {
            warn!("❌ No points provided for path generation");
            return String::new();
        }
        
        let mut path = format!("M {} {}", points[0].x, points[0].y);
        debug!("📍 Path start: M {} {}", points[0].x, points[0].y);
        
        for (i, point) in points.iter().skip(1).enumerate() {
            path = format!("{} L {} {}", path, point.x, point.y);
            debug!("📍 Path segment {}: L {} {}", i + 1, point.x, point.y);
        }
        
        path = format!("{} Z", path);
        debug!("📍 Final path: {}", path);
        path
    }
    
    fn create_grid_svg(bbox: &BoundingBox) -> String {
        debug!("📏 Creating grid SVG for bounds: min=({}, {}), size=({}, {})", 
               bbox.min_x, bbox.min_y, bbox.width, bbox.height);
        
        let mut grid = String::new();
        let grid_size: f64 = 50.0;
        debug!("📏 Grid size: {}", grid_size);
        
        // Use bbox values for canvas min/max to align grid with the viewbox
        let canvas_min_x: f64 = bbox.min_x;
        let canvas_min_y: f64 = bbox.min_y;
        let canvas_max_x: f64 = bbox.max_x;
        let canvas_max_y: f64 = bbox.max_y;
        debug!("📏 Canvas bounds: min=({}, {}), max=({}, {})", 
               canvas_min_x, canvas_min_y, canvas_max_x, canvas_max_y);
        
        // Calculate grid bounds relative to canvas
        let grid_start_x: f64 = (canvas_min_x / grid_size).floor() * grid_size;
        let grid_start_y: f64 = (canvas_min_y / grid_size).floor() * grid_size;
        let grid_end_x: f64 = (canvas_max_x / grid_size).ceil() * grid_size;
        let grid_end_y: f64 = (canvas_max_y / grid_size).ceil() * grid_size;
        debug!("📏 Grid bounds: start=({}, {}), end=({}, {})", 
               grid_start_x, grid_start_y, grid_end_x, grid_end_y);
        
        let mut vertical_lines = 0;
        let mut horizontal_lines = 0;
        
        // Vertical lines
        let mut x = grid_start_x;
        while x <= grid_end_x {
            grid.push_str(&format!(
                "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#dbeafe\" stroke-width=\"3\" opacity=\"0.9\"/>",
                x, canvas_min_y, x, canvas_max_y
            ));
            vertical_lines += 1;
            x += grid_size;
        }
        
        // Horizontal lines
        let mut y = grid_start_y;
        while y <= grid_end_y {
            grid.push_str(&format!(
                "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#dbeafe\" stroke-width=\"3\" opacity=\"0.9\"/>",
                canvas_min_x, y, canvas_max_x, y
            ));
            horizontal_lines += 1;
            y += grid_size;
        }
        
        debug!("📏 Grid created: {} vertical lines, {} horizontal lines", vertical_lines, horizontal_lines);
        debug!("📏 Grid SVG length: {} characters", grid.len());
        
        grid
    }
    
    pub fn get_shape_bounding_box(shape_data: &ShapeData) -> Result<BoundingBox, String> {
        info!("📦 Getting shape bounding box for type: {}", shape_data.shape_type);
        debug!("📊 Shape Parameters: {:?}", shape_data.parameters);
        debug!("🔄 Transformations: rotation={}, flip_x={}, flip_y={}", 
               shape_data.rotation, shape_data.flip_x, shape_data.flip_y);
        
        let shape = Self::get_shape(&shape_data.shape_type)?;
        debug!("✅ Shape instance created");
        
        // Generate original points
        let original_points = shape.generate_points(&shape_data.parameters);
        debug!("📍 Original points generated: {} points", original_points.len());
        
        // Calculate center for transformations
        let bbox = shape.get_bounding_box(&original_points);
        let center = Point {
            x: bbox.min_x + bbox.width / 2.0,
            y: bbox.min_y + bbox.height / 2.0,
        };
        debug!("🎯 Center calculated: ({}, {})", center.x, center.y);
        debug!("📦 Original bounding box: min=({}, {}), size=({}, {})", 
               bbox.min_x, bbox.min_y, bbox.width, bbox.height);
        
        // Apply transformations
        let transformed_points = apply_transformations(
            &original_points,
            shape_data.rotation,
            shape_data.flip_x,
            shape_data.flip_y,
            &center,
        );
        debug!("🔄 Transformations applied");
        
        let final_bbox = shape.get_bounding_box(&transformed_points);
        debug!("📦 Final bounding box: min=({}, {}), size=({}, {})", 
               final_bbox.min_x, final_bbox.min_y, final_bbox.width, final_bbox.height);
        
        Ok(final_bbox)
    }
    
    // Helper function to transform a single point
    fn apply_single_point_transformation(
        point: &Point,
        rotation: f64,
        flip_x: bool,
        flip_y: bool,
        center: &Point,
    ) -> Point {
        let radians = rotation.to_radians();
        let cos = radians.cos();
        let sin = radians.sin();
        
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
    }
}
