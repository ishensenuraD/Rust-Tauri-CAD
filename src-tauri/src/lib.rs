mod shapes;
mod dimensions;
mod svg_generator;

use shapes::ShapeData;
use svg_generator::SvgGenerator;
use log::{info, debug, warn};

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn generate_shape_svg(shape_data: ShapeData, include_dimensions: bool, show_grid: bool) -> Result<String, String> {
    info!("🎨 Tauri Command: generate_shape_svg called");
    debug!("📊 Command parameters: shape_type={}, include_dimensions={}, show_grid={}", 
           shape_data.shape_type, include_dimensions, show_grid);
    let result = SvgGenerator::generate_shape_svg(&shape_data, include_dimensions, show_grid);
    match &result {
        Ok(_) => info!("✅ generate_shape_svg completed successfully"),
        Err(e) => warn!("❌ generate_shape_svg failed: {}", e),
    }
    result
}

#[tauri::command]
fn get_shape_bounding_box(shape_data: ShapeData) -> Result<shapes::BoundingBox, String> {
    info!("📦 Tauri Command: get_shape_bounding_box called");
    debug!("📊 Command parameters: shape_type={}", shape_data.shape_type);
    let result = SvgGenerator::get_shape_bounding_box(&shape_data);
    match &result {
        Ok(_) => info!("✅ get_shape_bounding_box completed successfully"),
        Err(e) => warn!("❌ get_shape_bounding_box failed: {}", e),
    }
    result
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize logger with debug level
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Debug)
        .init();
    
    info!("🚀 Tauri CAD Shape Designer starting up");
    
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, generate_shape_svg, get_shape_bounding_box])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
