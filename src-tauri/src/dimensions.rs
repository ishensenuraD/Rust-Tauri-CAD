use crate::shapes::{Dimension, Point};

pub struct DimensionRenderer;

impl DimensionRenderer {
    pub fn create_dimension_line_svg(dimension: &Dimension) -> String {
        let dx = dimension.end_point.x - dimension.start_point.x;
        let dy = dimension.end_point.y - dimension.start_point.y;
        let length = (dx * dx + dy * dy).sqrt();
        
        if length < 0.1 {
            return String::new();
        }

        // Normalize direction
        let dir_x = dx / length;
        let dir_y = dy / length;
        
        // Calculate perpendicular direction for offset
        // For vertical dimensions (dir_x=0, dir_y=1), we want perp_x=1 (right side)
        // For horizontal dimensions (dir_x=1, dir_y=0), we want perp_y=1 (above the line)
        let (perp_x, perp_y) = if dy > 0.0 && dx.abs() < 0.1 {
            // Vertical dimension - point to the right
            (1.0, 0.0)
        } else if dx > 0.0 && dy.abs() < 0.1 {
            // Horizontal dimension - point upward
            (0.0, 1.0)
        } else {
            // Default calculation for other orientations
            (dir_y, -dir_x)
        };
        
        // Calculate offset positions
        let offset_start = Point {
            x: dimension.start_point.x + perp_x * dimension.offset,
            y: dimension.start_point.y + perp_y * dimension.offset,
        };
        
        let offset_end = Point {
            x: dimension.end_point.x + perp_x * dimension.offset,
            y: dimension.end_point.y + perp_y * dimension.offset,
        };

        // Calculate extension lines
        let extension_length = 5.0;
        let extension_start1 = Point {
            x: dimension.start_point.x + perp_x * (dimension.offset - extension_length),
            y: dimension.start_point.y + perp_y * (dimension.offset - extension_length),
        };
        
        let extension_start2 = Point {
            x: dimension.start_point.x + perp_x * dimension.offset,
            y: dimension.start_point.y + perp_y * dimension.offset,
        };
        
        let extension_end1 = Point {
            x: dimension.end_point.x + perp_x * (dimension.offset - extension_length),
            y: dimension.end_point.y + perp_y * (dimension.offset - extension_length),
        };
        
        let extension_end2 = Point {
            x: dimension.end_point.x + perp_x * dimension.offset,
            y: dimension.end_point.y + perp_y * dimension.offset,
        };

        // Calculate arrow positions
        let arrow_size = 8.0;
        let arrow_width = 6.0;
        
        // Arrow at end point (points back toward the line)
        let arrow1_tip = Point {
            x: offset_end.x,
            y: offset_end.y,
        };
        
        let arrow1_base = Point {
            x: offset_end.x - dir_x * arrow_size,
            y: offset_end.y - dir_y * arrow_size,
        };
        
        // Calculate perpendicular for arrow wings
        let perp1_x = -dir_y * arrow_width / 2.0;
        let perp1_y = dir_x * arrow_width / 2.0;
        
        let arrow1_wing1 = Point {
            x: arrow1_base.x + perp1_x,
            y: arrow1_base.y + perp1_y,
        };
        
        let arrow1_wing2 = Point {
            x: arrow1_base.x - perp1_x,
            y: arrow1_base.y - perp1_y,
        };
        
        // Arrow at start point (points back toward the line)
        let arrow2_tip = Point {
            x: offset_start.x,
            y: offset_start.y,
        };
        
        let arrow2_base = Point {
            x: offset_start.x + dir_x * arrow_size,
            y: offset_start.y + dir_y * arrow_size,
        };
        
        let arrow2_wing1 = Point {
            x: arrow2_base.x + perp1_x,
            y: arrow2_base.y + perp1_y,
        };
        
        let arrow2_wing2 = Point {
            x: arrow2_base.x - perp1_x,
            y: arrow2_base.y - perp1_y,
        };

        // Generate SVG elements
        let mut svg = String::new();

        // Extension lines
        svg.push_str(&format!(
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"gray\" stroke-width=\"1\"/>",
            extension_start1.x, extension_start1.y, extension_start2.x, extension_start2.y
        ));
        svg.push_str(&format!(
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"gray\" stroke-width=\"1\"/>",
            extension_end1.x, extension_end1.y, extension_end2.x, extension_end2.y
        ));

        // Main dimension line
        svg.push_str(&format!(
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"black\" stroke-width=\"2\"/>",
            offset_start.x, offset_start.y, offset_end.x, offset_end.y
        ));

        // Arrows
        svg.push_str(&format!(
            "<polygon points=\"{},{} {},{} {},{}\" fill=\"black\"/>",
            arrow1_tip.x, arrow1_tip.y,
            arrow1_wing1.x, arrow1_wing1.y,
            arrow1_wing2.x, arrow1_wing2.y
        ));
        svg.push_str(&format!(
            "<polygon points=\"{},{} {},{} {},{}\" fill=\"black\"/>",
            arrow2_tip.x, arrow2_tip.y,
            arrow2_wing1.x, arrow2_wing1.y,
            arrow2_wing2.x, arrow2_wing2.y
        ));

        // Label
        svg.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"Arial\" font-size=\"14\" fill=\"black\">{}</text>",
            dimension.label_position.x, dimension.label_position.y, dimension.label
        ));

        svg
    }

    pub fn create_angle_dimension_svg(center: &Point, radius: f64, label: &str) -> String {
        let label_x = center.x + radius + 10.0;
        let label_y = center.y - 10.0;

        format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"none\" stroke=\"black\" stroke-width=\"1\" stroke-dasharray=\"2,2\"/>
             <text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"Arial\" font-size=\"14\" fill=\"black\">{}</text>",
            center.x, center.y, radius, label_x, label_y, label
        )
    }

    pub fn create_radius_dimension_svg(center: &Point, radius_point: &Point, label: &str) -> String {
        let label_x = (center.x + radius_point.x) / 2.0 + 10.0;
        let label_y = (center.y + radius_point.y) / 2.0 - 10.0;

        format!(
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"black\" stroke-width=\"1\" stroke-dasharray=\"2,2\"/>
             <text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"Arial\" font-size=\"14\" fill=\"black\">{}</text>",
            center.x, center.y, radius_point.x, radius_point.y, label_x, label_y, label
        )
    }
}
