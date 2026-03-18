import { invoke } from '@tauri-apps/api/core';

export const TauriAPI = {
  async generateShapeSVG(shapeData, includeDimensions = true, showGrid = true) {
    try {
      return await invoke('generate_shape_svg', {
        shapeData,
        includeDimensions,
        showGrid
      });
    } catch (error) {
      console.error('Error generating shape SVG:', error);
      throw error;
    }
  },

  async getShapeBoundingBox(shapeData) {
    try {
      return await invoke('get_shape_bounding_box', { shapeData });
    } catch (error) {
      console.error('Error getting shape bounding box:', error);
      throw error;
    }
  },

  async calculateShapeArea(shapeData) {
    try {
      return await invoke('calculate_shape_area', { shapeData });
    } catch (error) {
      console.error('Error calculating shape area:', error);
      throw error;
    }
  },

  async calculateShapePerimeter(shapeData) {
    try {
      return await invoke('calculate_shape_perimeter', { shapeData });
    } catch (error) {
      console.error('Error calculating shape perimeter:', error);
      throw error;
    }
  }
};
