export const canvasUtils = {
  // Zoom levels
  zoomLevels: [0.25, 0.5, 0.75, 1, 1.25, 1.5, 2, 3, 4],
  
  // Default zoom level
  defaultZoom: 1,
  
  // Get next zoom level
  getNextZoomLevel: (currentZoom, direction = 'in') => {
    const { zoomLevels } = canvasUtils;
    const currentIndex = zoomLevels.findIndex(level => level >= currentZoom);
    
    if (direction === 'in') {
      return zoomLevels[Math.min(currentIndex + 1, zoomLevels.length - 1)];
    } else {
      return zoomLevels[Math.max(currentIndex - 1, 0)];
    }
  },
  
  // Calculate viewBox for SVG
  calculateViewBox: (svgElement, zoom) => {
    if (!svgElement) return null;
    
    const bbox = svgElement.getBBox();
    const padding = 20;
    
    return {
      x: bbox.x - padding,
      y: bbox.y - padding,
      width: (bbox.width + padding * 2) / zoom,
      height: (bbox.height + padding * 2) / zoom,
    };
  },
  
  // Apply zoom to SVG
  applyZoom: (svgElement, zoom) => {
    if (!svgElement) return;
    
    const viewBox = canvasUtils.calculateViewBox(svgElement, zoom);
    if (viewBox) {
      svgElement.setAttribute('viewBox', `${viewBox.x} ${viewBox.y} ${viewBox.width} ${viewBox.height}`);
    }
  },
  
  // Reset zoom to fit
  resetZoom: (svgElement) => {
    canvasUtils.applyZoom(svgElement, canvasUtils.defaultZoom);
  },
  
  // Zoom in
  zoomIn: (svgElement, currentZoom) => {
    const newZoom = canvasUtils.getNextZoomLevel(currentZoom, 'in');
    canvasUtils.applyZoom(svgElement, newZoom);
    return newZoom;
  },
  
  // Zoom out
  zoomOut: (svgElement, currentZoom) => {
    const newZoom = canvasUtils.getNextZoomLevel(currentZoom, 'out');
    canvasUtils.applyZoom(svgElement, newZoom);
    return newZoom;
  },
  
  // Get scale information
  getScaleInfo: (zoom) => {
    return {
      scale: zoom,
      percentage: Math.round(zoom * 100),
      ratio: `1:${Math.round(1 / zoom)}`,
    };
  },
  
  // Generate grid pattern
  generateGridPattern: (size = 50) => {
    return {
      pattern: `url("data:image/svg+xml,%3Csvg width='${size}' height='${size}' xmlns='http://www.w3.org/2000/svg'%3E%3Cdefs%3E%3Cpattern id='grid' width='${size}' height='${size}' patternUnits='userSpaceOnUse'%3E%3Cpath d='M ${size} 0 L 0 0 0 ${size}' fill='none' stroke='%23e0e0e0' stroke-width='1'/%3E%3C/pattern%3E%3C/defs%3E%3Crect width='100%25' height='100%25' fill='url(%23grid)'/%3E%3C/svg%3E")`,
      size,
    };
  },
  
  // Format coordinates for display
  formatCoordinates: (x, y, precision = 1) => {
    return `(${x.toFixed(precision)}, ${y.toFixed(precision)})`;
  },
  
  // Calculate distance between two points
  calculateDistance: (x1, y1, x2, y2) => {
    return Math.sqrt(Math.pow(x2 - x1, 2) + Math.pow(y2 - y1, 2));
  },
  
  // Check if point is within bounding box
  isPointInBoundingBox: (x, y, bbox) => {
    return x >= bbox.x && x <= bbox.x + bbox.width &&
           y >= bbox.y && y <= bbox.y + bbox.height;
  },
  
  // Get mouse position relative to SVG
  getRelativeMousePosition: (event, svgContainer) => {
    // Get actual SVG element from container
    const svgElement = svgContainer.querySelector('svg');
    if (!svgElement) {
      return { x: 0, y: 0 };
    }
    
    // Check if the SVG element has the createSVGPoint method
    if (!svgElement.createSVGPoint) {
      // Fallback to manual calculation using getBoundingClientRect
      const rect = svgElement.getBoundingClientRect();
      const viewBox = svgElement.getAttribute('viewBox').split(' ').map(Number);
      
      if (viewBox.length === 4) {
        // Calculate scale factors from viewBox to actual size
        const scaleX = viewBox[2] / rect.width;
        const scaleY = viewBox[3] / rect.height;
        
        // Calculate mouse position relative to viewBox
        const relativeX = (event.clientX - rect.left) * scaleX + viewBox[0];
        const relativeY = (event.clientY - rect.top) * scaleY + viewBox[1];
        
        return { x: relativeX, y: relativeY };
      }
      
      // Final fallback - simple relative position
      return {
        x: event.clientX - rect.left,
        y: event.clientY - rect.top
      };
    }
    
    const pt = svgElement.createSVGPoint();
    pt.x = event.clientX;
    pt.y = event.clientY;
    
    const svgP = pt.matrixTransform(svgElement.getScreenCTM().inverse());
    return {
      x: svgP.x,
      y: svgP.y,
    };
  },
};

export default canvasUtils;
