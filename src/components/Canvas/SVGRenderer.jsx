import React, { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

const SVGRenderer = ({ shapeData, includeDimensions = true, showGrid = true }) => {
  const [svgContent, setSvgContent] = useState('');
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);

  useEffect(() => {
    const generateSVG = async () => {
      try {
        setLoading(true);
        setError(null);
        
        // Convert shape data to match Rust struct
        const rustShapeData = {
          shape_type: shapeData.type,
          parameters: shapeData.parameters,
          rotation: shapeData.rotation,
          flip_x: shapeData.flipX,
          flip_y: shapeData.flipY,
        };

        const svg = await invoke('generate_shape_svg', {
          shapeData: rustShapeData,
          includeDimensions: includeDimensions,
          showGrid: showGrid,
        });

        setSvgContent(svg);
      } catch (err) {
        console.error('Error generating SVG:', err);
        setError('Failed to generate shape preview');
      } finally {
        setLoading(false);
      }
    };

    if (shapeData) {
      generateSVG();
    }
  }, [shapeData, includeDimensions, showGrid]);

  if (loading) {
    return (
      <div className="flex items-center justify-center h-full">
        <div className="flex flex-col items-center space-y-4">
          <div className="w-10 h-10 border-4 border-cad-blue-500/30 border-t-cad-blue-500 rounded-full animate-spin"></div>
          <div className="text-cad-blue-600 font-semibold">Generating preview...</div>
        </div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="flex items-center justify-center h-full">
        <div className="text-red-500">{error}</div>
      </div>
    );
  }

  return (
    <div className="w-full h-full flex items-center justify-center bg-white rounded-xl overflow-hidden">
      {svgContent ? (
        <div
          dangerouslySetInnerHTML={{ __html: svgContent }}
          className="w-full h-full flex items-center justify-center overflow-hidden"
        />
      ) : (
        <div className="flex flex-col items-center justify-center text-cad-gray">
          <div className="w-20 h-20 border-4 border-dashed border-cad-blue-300 rounded-full mb-6 animate-pulse-slow"></div>
          <div className="text-cad-gray font-semibold text-lg mb-2">No shape to display</div>
          <div className="text-cad-blue-500 text-sm font-medium bg-cad-blue-50 px-4 py-2 rounded-lg border border-cad-blue-200">
            Select a shape from library
          </div>
        </div>
      )}
    </div>
  );
};

export default SVGRenderer;
