import React, { useState, useRef, useEffect } from 'react';


import { useSelector } from 'react-redux';


import SVGRenderer from './SVGRenderer';


import canvasUtils from './canvasUtils';
import { TauriAPI } from '../../services/tauriAPI';





const Canvas = () => {


  const { currentShape, selectedShapeType } = useSelector((state) => state.shape);


  const [zoom, setZoom] = useState(canvasUtils.defaultZoom);


  const [showDimensions, setShowDimensions] = useState(true);


  const [showGrid, setShowGrid] = useState(true);


  const [mousePosition, setMousePosition] = useState({ x: 0, y: 0 });


  const [isPanning, setIsPanning] = useState(false);


  const [panOffset, setPanOffset] = useState({ x: 0, y: 0 });


  const [isDragging, setIsDragging] = useState(false);


  const [dragStart, setDragStart] = useState({ x: 0, y: 0 });


  const [shapeCalculations, setShapeCalculations] = useState({ area: 0, perimeter: 0 });


  const svgRef = useRef(null);


  const canvasRef = useRef(null);





  // Apply zoom whenever it changes


  useEffect(() => {


    applyZoomToSVG(zoom);


  }, [zoom]);





  // Set initial viewBox when SVG content changes


  useEffect(() => {


    if (svgRef.current && currentShape) {


      // Small delay to ensure SVG is rendered


      setTimeout(() => {


        applyZoomToSVG(zoom);


      }, 100);


    }


  }, [currentShape]);





  // Calculate area and perimeter when shape changes
  useEffect(() => {
    const calculateShapeProperties = async () => {
      if (currentShape && currentShape.type) {
        try {
          // Convert the shape object to match backend expectations
          const shapeDataForBackend = {
            shape_type: currentShape.type,
            parameters: currentShape.parameters,
            rotation: currentShape.rotation || 0,
            flip_x: currentShape.flipX || false,
            flip_y: currentShape.flipY || false
          };
          
          const [area, perimeter] = await Promise.all([
            TauriAPI.calculateShapeArea(shapeDataForBackend),
            TauriAPI.calculateShapePerimeter(shapeDataForBackend)
          ]);
          setShapeCalculations({ area, perimeter });
        } catch (error) {
          console.error('Error calculating shape properties:', error);
          setShapeCalculations({ area: 0, perimeter: 0 });
        }
      }
    };

    calculateShapeProperties();
  }, [currentShape]);





  const applyZoomToSVG = (zoomLevel) => {


    if (svgRef.current) {


      const svgElement = svgRef.current.querySelector('svg');


      if (svgElement) {


        // Get the original viewBox


        const bbox = svgElement.getBBox();


        const padding = 50;


        const originalViewBox = {


          x: bbox.x - padding,


          y: bbox.y - padding,


          width: bbox.width + padding * 2,


          height: bbox.height + padding * 2


        };

        

        

        // Calculate scaled viewBox for zoom


        const centerX = originalViewBox.x + originalViewBox.width / 2;


        const centerY = originalViewBox.y + originalViewBox.height / 2;


        const scaledWidth = originalViewBox.width / zoomLevel;


        const scaledHeight = originalViewBox.height / zoomLevel;


        const scaledX = centerX - scaledWidth / 2;


        const scaledY = centerY - scaledHeight / 2;

        

        

        // Apply scaled viewBox


        svgElement.setAttribute('viewBox', 


          `${scaledX} ${scaledY} ${scaledWidth} ${scaledHeight}`


        );

        

        

        // Remove CSS transform since we're using viewBox scaling


        svgElement.style.transform = 'none';


        svgElement.style.transition = 'none';


      }


    }


  };





  const handleZoomIn = () => {


    const newZoom = Math.min(4, zoom + 0.25);


    setZoom(newZoom);


  };





  const handleZoomOut = () => {


    const newZoom = Math.max(0.25, zoom - 0.25);


    setZoom(newZoom);


  };





  const handleResetZoom = () => {


    if (svgRef.current) {


      canvasUtils.resetZoom(svgRef.current);


      setZoom(canvasUtils.defaultZoom);


    }


  };





  const handleWheel = (event) => {


    event.preventDefault();


    const delta = event.deltaY > 0 ? -0.1 : 0.1;


    const newZoom = Math.max(0.25, Math.min(4, zoom + delta));


    setZoom(newZoom);


  };





  const handleMouseDown = (event) => {

    if (event.button === 0) {

      setIsDragging(true);


      setDragStart({ x: event.clientX - panOffset.x, y: event.clientY - panOffset.y });


      setIsPanning(true);


      event.preventDefault();


    }


  };





  const handleMouseMove = (event) => {


    if (svgRef.current) {


      const pos = canvasUtils.getRelativeMousePosition(event, svgRef.current);


      setMousePosition(pos);


    }





    if (isDragging) {


      const newPanOffset = {


        x: event.clientX - dragStart.x,


        y: event.clientY - dragStart.y


      };


      setPanOffset(newPanOffset);

      

      

      if (svgRef.current) {


        const svg = svgRef.current.querySelector('svg');


        if (svg) {


          // Get current viewBox


          const viewBox = svg.getAttribute('viewBox').split(' ').map(Number);


          const currentX = viewBox[0];


          const currentY = viewBox[1];


          const currentWidth = viewBox[2];


          const currentHeight = viewBox[3];

          

          

          // Apply pan offset (scaled by zoom level)


          const panScale = 0.5 / zoom; // Adjust pan sensitivity based on zoom


          const newX = currentX - (newPanOffset.x * panScale);


          const newY = currentY - (newPanOffset.y * panScale);

          

          

          svg.setAttribute('viewBox', `${newX} ${newY} ${currentWidth} ${currentHeight}`);


        }


      }


    }


  };





  const handleMouseUp = () => {


    setIsDragging(false);


    setIsPanning(false);


  };





  const handleResetView = () => {


    setZoom(canvasUtils.defaultZoom);


    setPanOffset({ x: 0, y: 0 });


    // Re-apply zoom with reset pan offset


    setTimeout(() => applyZoomToSVG(canvasUtils.defaultZoom), 50);


  };





  const scaleInfo = canvasUtils.getScaleInfo(zoom);





  return (
    <div className="relative h-full">
      {/* Canvas Area */}
      <div 
        ref={canvasRef}
        className={`canvas-modern h-96 lg:h-[500px] xl:h-[600px] relative overflow-hidden ${
          isPanning ? 'panning cursor-move' : 'cursor-grab'
        }`}
        onWheel={handleWheel}
        onMouseDown={handleMouseDown}
        onMouseUp={handleMouseUp}
        onMouseLeave={handleMouseUp}
      >
        <div className="absolute top-4 left-4 z-10 flex items-center space-x-3">
        </div>

        <div 
          ref={svgRef}
          className={`w-full h-full transition-all duration-150 ${
            isPanning ? 'cursor-grabbing' : 'cursor-grab'
          }`}
          onMouseMove={handleMouseMove}
        >
          <SVGRenderer 
            shapeData={currentShape} 
            includeDimensions={showDimensions}
            showGrid={showGrid}
          />
        </div>
      </div>
      
      
      {/* Canvas Info Bar */}
      <div className="mt-4 flex items-center justify-between text-sm text-cad-gray bg-white/70 backdrop-blur-sm rounded-xl p-4 border border-cad-border/50 shadow-cad-md">
        <div className="flex items-center space-x-5">
          <span className="flex items-center font-medium">
            <span className="w-3 h-3 bg-gradient-to-r from-cad-blue-400 to-cad-blue-600 rounded-full mr-2 animate-pulse-slow shadow-cad-sm"></span>
            <span className="text-cad-dark">Live Preview</span>
          </span>
          <span className="px-3 py-1 bg-cad-blue-100 text-cad-blue-700 rounded-lg font-semibold text-xs">Scale: {scaleInfo.percentage}%</span>
          <span className="text-cad-gray text-xs">Ratio: {scaleInfo.ratio}</span>
          <span className="coordinate-display font-mono text-xs bg-cad-white px-3 py-1.5 rounded-lg border border-cad-border shadow-sm">
            {canvasUtils.formatCoordinates(mousePosition.x, mousePosition.y)}
          </span>
        </div>

        <div className="flex items-center space-x-2">
          <button
            onClick={handleZoomIn}
            className="zoom-control px-4 py-2 text-xs font-bold rounded-xl transition-all duration-300 hover:shadow-cad-md hover:transform hover:scale-105 hover:-translate-y-0.5"
          >
            Zoom In
          </button>

          <button
            onClick={handleZoomOut}
            className="zoom-control px-4 py-2 text-xs font-bold rounded-xl transition-all duration-300 hover:shadow-cad-md hover:transform hover:scale-105 hover:-translate-y-0.5"
          >
            Zoom Out
          </button>

          <button
            onClick={handleResetView}
            className="zoom-control px-4 py-2 text-xs font-bold rounded-xl transition-all duration-300 bg-gradient-to-r from-cad-blue-500 to-cad-blue-600 text-white border-cad-blue-700 shadow-cad-md hover:shadow-cad-lg hover:transform hover:scale-105 hover:-translate-y-0.5"
          >
            Reset
          </button>
        </div>
      </div>
      
      {/* Status Bar */}
      <div className="mt-4 p-4 bg-gradient-to-r from-cad-blue-50/80 via-cad-white/80 to-cad-blue-50/80 backdrop-blur-sm rounded-xl border border-cad-border/50 shadow-cad-md">
        <div className="flex items-center justify-between text-xs">
          <div className="flex items-center space-x-4">
            <span className="text-cad-gray font-medium">Canvas ready</span>
            
            <button
              onClick={() => setShowGrid(!showGrid)}
              className={`px-3 py-1.5 rounded-full font-bold text-xs transition-all duration-300 border ${
                showGrid
                  ? 'bg-black text-white border-black shadow-cad-md'
                  : 'bg-white text-black border-gray-400 hover:bg-gray-100 hover:shadow-cad-sm'
              }`}
            >
              Grid {showGrid ? 'ON' : 'OFF'}
            </button>
            
            <button
              onClick={() => setShowDimensions(!showDimensions)}
              className={`px-3 py-1.5 rounded-full font-bold text-xs transition-all duration-300 border ${
                showDimensions
                  ? 'bg-black text-white border-black shadow-cad-md'
                  : 'bg-white text-black border-gray-400 hover:bg-gray-100 hover:shadow-cad-sm'
              }`}
            >
              Dims {showDimensions ? 'ON' : 'OFF'}
            </button>

            {/* Shape Calculations */}
            {currentShape && (
              <div className="flex items-center space-x-3 px-3 py-1.5 bg-gradient-to-r from-cad-green-50 to-cad-blue-50 rounded-full border border-cad-green-200 shadow-cad-sm">
                <span className="text-cad-green-700 font-bold text-xs">Area:</span>
                <span className="text-cad-dark font-mono text-xs font-semibold">{shapeCalculations.area.toFixed(2)}mm²</span>
                <span className="text-cad-blue-700 font-bold text-xs">Perimeter:</span>
                <span className="text-cad-dark font-mono text-xs font-semibold">{shapeCalculations.perimeter.toFixed(2)}mm</span>
              </div>
            )}

            {isPanning && (
              <span className="px-3 py-1.5 bg-gradient-to-r from-cad-blue-500 to-cad-blue-600 text-white rounded-full font-bold text-xs animate-pulse shadow-cad-md">
                Panning
              </span>
            )}
          </div>
          
          
          <span className="bg-gradient-to-r from-cad-blue-500 to-cad-blue-600 text-white px-4 py-2 rounded-full font-bold text-xs shadow-cad-md border border-cad-blue-700/50">
            {selectedShapeType.charAt(0).toUpperCase() + selectedShapeType.slice(1)} Shape
          </span>
        </div>
      </div>
    </div>
  );
};

export default Canvas;
