import React from 'react';
import { useSelector, useDispatch } from 'react-redux';
import { updateParameter, setRotation, setFlipX, setFlipY } from '../../store/shapeSlice';

const ShapeEditor = () => {
  const dispatch = useDispatch();
  const { currentShape, selectedShapeType } = useSelector((state) => state.shape);

  const handleParameterChange = (parameter, value) => {
    dispatch(updateParameter({ parameter, value: Number(value) }));
  };

  const handleRotationChange = (rotation) => {
    dispatch(setRotation(rotation));
  };

  const handleFlipX = (flipX) => {
    dispatch(setFlipX(flipX));
  };

  const handleFlipY = (flipY) => {
    dispatch(setFlipY(flipY));
  };

  const renderParameterInputs = () => {
    const parameters = currentShape.parameters;
    
    switch (selectedShapeType) {
      case 'rectangle':
        return (
          <>
            <div>
              <label className="block text-sm font-medium text-cad-dark mb-1">Width (mm)</label>
              <input
                type="number"
                value={parameters.width}
                onChange={(e) => handleParameterChange('width', e.target.value)}
                className="input-modern w-full px-3 py-2"
                min="1"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-cad-dark mb-1">Height (mm)</label>
              <input
                type="number"
                value={parameters.height}
                onChange={(e) => handleParameterChange('height', e.target.value)}
                className="input-modern w-full px-3 py-2"
                min="1"
              />
            </div>
          </>
        );
      
      case 'circle':
        return (
          <div>
            <label className="block text-sm font-medium text-cad-dark mb-1">Radius (mm)</label>
            <input
              type="number"
              value={parameters.radius}
              onChange={(e) => handleParameterChange('radius', e.target.value)}
              className="input-modern w-full px-3 py-2"
              min="1"
            />
          </div>
        );
      
      case 'triangle':
        return (
          <>
            <div>
              <label className="block text-sm font-medium text-cad-dark mb-1">Base (mm)</label>
              <input
                type="number"
                value={parameters.base}
                onChange={(e) => handleParameterChange('base', e.target.value)}
                className="input-modern w-full px-3 py-2"
                min="1"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-cad-dark mb-1">Height (mm)</label>
              <input
                type="number"
                value={parameters.height}
                onChange={(e) => handleParameterChange('height', e.target.value)}
                className="input-modern w-full px-3 py-2"
                min="1"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-cad-dark mb-1">Angle (degrees)</label>
              <input
                type="number"
                value={parameters.angle}
                onChange={(e) => handleParameterChange('angle', e.target.value)}
                className="input-modern w-full px-3 py-2"
                min="1"
                max="179"
              />
            </div>
          </>
        );
      
      case 'lshape':
        return (
          <>
            <div>
              <label className="block text-sm font-medium text-cad-dark mb-1">Outer Width (mm)</label>
              <input
                type="number"
                value={parameters.outerWidth}
                onChange={(e) => handleParameterChange('outerWidth', e.target.value)}
                className="input-modern w-full px-3 py-2"
                min="1"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-cad-dark mb-1">Outer Height (mm)</label>
              <input
                type="number"
                value={parameters.outerHeight}
                onChange={(e) => handleParameterChange('outerHeight', e.target.value)}
                className="input-modern w-full px-3 py-2"
                min="1"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-cad-dark mb-1">Inner Width (mm)</label>
              <input
                type="number"
                value={parameters.innerWidth}
                onChange={(e) => handleParameterChange('innerWidth', e.target.value)}
                className="input-modern w-full px-3 py-2"
                min="1"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-cad-dark mb-1">Inner Height (mm)</label>
              <input
                type="number"
                value={parameters.innerHeight}
                onChange={(e) => handleParameterChange('innerHeight', e.target.value)}
                className="input-modern w-full px-3 py-2"
                min="1"
              />
            </div>
          </>
        );
      
      case 'trapezoid':
        return (
          <>
            <div>
              <label className="block text-sm font-medium text-cad-dark mb-1">Top Width (mm)</label>
              <input
                type="number"
                value={parameters.topWidth}
                onChange={(e) => handleParameterChange('topWidth', e.target.value)}
                className="input-modern w-full px-3 py-2"
                min="1"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-cad-dark mb-1">Bottom Width (mm)</label>
              <input
                type="number"
                value={parameters.bottomWidth}
                onChange={(e) => handleParameterChange('bottomWidth', e.target.value)}
                className="input-modern w-full px-3 py-2"
                min="1"
              />
            </div>
            <div>
              <label className="block text-sm font-medium text-cad-dark mb-1">Height (mm)</label>
              <input
                type="number"
                value={parameters.height}
                onChange={(e) => handleParameterChange('height', e.target.value)}
                className="input-modern w-full px-3 py-2"
                min="1"
              />
            </div>
          </>
        );
      
      default:
        return null;
    }
  };

  return (
    <div className="bg-white/85 backdrop-blur-lg rounded-2xl shadow-cad-xl border border-cad-border/40 p-5 hover:bg-white/90 transition-all duration-300 hover:shadow-cad-2xl hover:border-cad-blue-200/50 relative overflow-hidden">
      <div className="absolute inset-0 bg-gradient-to-br from-cad-blue-50/20 via-transparent to-cad-blue-100/10 pointer-events-none"></div>
      <h3 className="text-lg font-semibold text-cad-dark mb-5 flex items-center relative z-10">
        <div className="w-3 h-3 bg-gradient-to-r from-cad-blue-400 to-cad-blue-600 rounded-full mr-3 shadow-cad-md animate-pulse-slow"></div>
        Dimension Editor
      </h3>
      
      {/* Parameter Inputs */}
      <div className="space-y-4 mb-6 relative z-10">
        {renderParameterInputs()}
      </div>
      
      {/* Transform Controls */}
      <div className="border-t border-cad-border/40 pt-5 relative z-10">
        <h4 className="text-sm font-semibold text-cad-dark mb-4 flex items-center">
          <div className="w-2 h-2 bg-cad-blue-400 rounded-full mr-2 animate-pulse-slow"></div>
          Transformations
        </h4>
        
        {/* Rotation */}
        <div className="mb-5">
          <label className="block text-sm font-medium text-cad-dark mb-3">Rotation</label>
          <div className="grid grid-cols-2 gap-2">
            {[0, 90, 180, 270].map((rotation) => (
              <button
                key={rotation}
                onClick={() => handleRotationChange(rotation)}
                className={`px-3 py-2.5 text-sm font-semibold rounded-xl transition-all duration-300 border relative overflow-hidden group backdrop-blur-sm ${
                  currentShape.rotation === rotation
                    ? 'bg-gradient-to-r from-cad-blue-600 to-cad-blue-700 text-white border-cad-blue-800 shadow-cad-md transform scale-105 hover:scale-110 hover:shadow-cad-lg'
                    : 'bg-white/60 hover:bg-cad-blue-50/80 text-cad-dark border-cad-border/40 hover:border-cad-blue-300/60 hover:shadow-cad-sm hover:transform hover:scale-105 hover:-translate-y-0.5 hover:backdrop-blur-md'
                }`}
                style={currentShape.rotation === rotation ? {
                  background: 'linear-gradient(to right, #2563eb, #1d4ed8)',
                  color: 'white',
                  borderColor: '#1e40af'
                } : {}}
              >
                {currentShape.rotation === rotation && (
                  <div className="absolute inset-0 bg-gradient-to-r from-cad-blue-400/20 to-cad-blue-600/20 animate-pulse-slow"></div>
                )}
                {currentShape.rotation !== rotation && (
                  <div className="absolute inset-0 bg-gradient-to-r from-transparent via-cad-blue-50/30 to-transparent opacity-0 group-hover:opacity-100 transition-opacity duration-300"></div>
                )}
                <span className="relative z-10">{rotation}°</span>
              </button>
            ))}
          </div>
        </div>
        
        {/* Flip Controls */}
        <div>
          <label className="block text-sm font-medium text-cad-dark mb-3">Flip</label>
          <div className="flex space-x-2">
            <button
              onClick={() => handleFlipX(!currentShape.flipX)}
              className={`flex-1 px-3 py-2.5 text-sm font-semibold rounded-xl transition-all duration-300 border relative overflow-hidden group backdrop-blur-sm ${
                currentShape.flipX
                  ? 'bg-gradient-to-r from-cad-blue-600 to-cad-blue-700 text-white border-cad-blue-800 shadow-cad-md transform scale-105 hover:scale-110 hover:shadow-cad-lg'
                  : 'bg-white/60 hover:bg-cad-blue-50/80 text-cad-dark border-cad-border/40 hover:border-cad-blue-300/60 hover:shadow-cad-sm hover:transform hover:scale-105 hover:-translate-y-0.5 hover:backdrop-blur-md'
              }`}
              style={currentShape.flipX ? {
                background: 'linear-gradient(to right, #2563eb, #1d4ed8)',
                color: 'white',
                borderColor: '#1e40af'
              } : {}}
            >
              {currentShape.flipX && (
                <div className="absolute inset-0 bg-gradient-to-r from-cad-blue-400/20 to-cad-blue-600/20 animate-pulse-slow"></div>
              )}
              {!currentShape.flipX && (
                <div className="absolute inset-0 bg-gradient-to-r from-transparent via-cad-blue-50/30 to-transparent opacity-0 group-hover:opacity-100 transition-opacity duration-300"></div>
              )}
              <span className="relative z-10">Flip X</span>
            </button>
            <button
              onClick={() => handleFlipY(!currentShape.flipY)}
              className={`flex-1 px-3 py-2.5 text-sm font-semibold rounded-xl transition-all duration-300 border relative overflow-hidden group backdrop-blur-sm ${
                currentShape.flipY
                  ? 'bg-gradient-to-r from-cad-blue-600 to-cad-blue-700 text-white border-cad-blue-800 shadow-cad-md transform scale-105 hover:scale-110 hover:shadow-cad-lg'
                  : 'bg-white/60 hover:bg-cad-blue-50/80 text-cad-dark border-cad-border/40 hover:border-cad-blue-300/60 hover:shadow-cad-sm hover:transform hover:scale-105 hover:-translate-y-0.5 hover:backdrop-blur-md'
              }`}
              style={currentShape.flipY ? {
                background: 'linear-gradient(to right, #2563eb, #1d4ed8)',
                color: 'white',
                borderColor: '#1e40af'
              } : {}}
            >
              {currentShape.flipY && (
                <div className="absolute inset-0 bg-gradient-to-r from-cad-blue-400/20 to-cad-blue-600/20 animate-pulse-slow"></div>
              )}
              {!currentShape.flipY && (
                <div className="absolute inset-0 bg-gradient-to-r from-transparent via-cad-blue-50/30 to-transparent opacity-0 group-hover:opacity-100 transition-opacity duration-300"></div>
              )}
              <span className="relative z-10">Flip Y</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};

export default ShapeEditor;
