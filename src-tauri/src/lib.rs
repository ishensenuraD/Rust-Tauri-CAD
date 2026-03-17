mod shapes;
mod dimensions;
mod svg_generator;

use shapes::ShapeData;
use svg_generator::SvgGenerator;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn generate_shape_svg(shape_data: ShapeData, include_dimensions: bool, show_grid: bool) -> Result<String, String> {
    SvgGenerator::generate_shape_svg(&shape_data, include_dimensions, show_grid)
}

#[tauri::command]
fn get_shape_bounding_box(shape_data: ShapeData) -> Result<shapes::BoundingBox, String> {
    SvgGenerator::get_shape_bounding_box(&shape_data)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, generate_shape_svg, get_shape_bounding_box])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
