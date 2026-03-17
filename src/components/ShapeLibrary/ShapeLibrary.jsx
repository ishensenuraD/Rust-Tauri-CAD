import React from 'react';
import { useSelector, useDispatch } from 'react-redux';
import { setShapeType } from '../../store/shapeSlice';

const ShapeLibrary = () => {
  const dispatch = useDispatch();
  const { selectedShapeType, availableShapes } = useSelector((state) => state.shape);

  const shapeButtons = [
    { type: 'rectangle', label: 'Rectangle', icon: '▭' },
    { type: 'circle', label: 'Circle', icon: '○' },
    { type: 'triangle', label: 'Triangle', icon: '△' },
    { type: 'lshape', label: 'L-Shape', icon: '└' },
    { type: 'trapezoid', label: 'Trapezoid', icon: '▱' }
  ];

  const handleShapeSelect = (shapeType) => {
    dispatch(setShapeType(shapeType));
  };

  return (
    <div className="bg-white/80 backdrop-blur-sm rounded-2xl shadow-cad-lg border border-cad-border/50 p-5">
      <h3 className="text-lg font-semibold text-cad-dark mb-5 flex items-center">
        <div className="w-3 h-3 bg-gradient-to-r from-cad-blue-400 to-cad-blue-600 rounded-full mr-3 shadow-cad-md"></div>
        Shape Library
      </h3>
      <div className="space-y-3">
        {shapeButtons.map((shape) => (
          <button
            key={shape.type}
            onClick={() => handleShapeSelect(shape.type)}
            className={`w-full flex items-center space-x-4 px-4 py-3.5 rounded-xl transition-all duration-300 border relative overflow-hidden group ${
              selectedShapeType === shape.type
                ? 'bg-gradient-to-r from-cad-blue-600 to-cad-blue-700 text-white border-cad-blue-800 shadow-cad-lg transform scale-[1.02]'
                : 'bg-cad-surface/50 hover:bg-cad-blue-50 text-cad-dark border-cad-border/50 hover:border-cad-blue-300 hover:shadow-cad-md hover:transform hover:scale-[1.01] hover:-translate-y-0.5'
            }`}
          >
            {selectedShapeType === shape.type && (
              <div className="absolute inset-0 bg-gradient-to-r from-cad-blue-400/20 to-cad-blue-600/20 animate-pulse-slow"></div>
            )}
            <span className="text-2xl filter transition-all duration-300 group-hover:scale-110 group-hover:rotate-6 relative z-10">
              {shape.icon}
            </span>
            <span className="font-medium text-sm relative z-10">{shape.label}</span>
            {selectedShapeType === shape.type && (
              <div className="absolute right-3 top-1/2 transform -translate-y-1/2">
                <div className="w-5 h-5 bg-white/30 rounded-full flex items-center justify-center">
                  <svg className="w-3 h-3 text-white" fill="currentColor" viewBox="0 0 20 20">
                    <path fillRule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clipRule="evenodd" />
                  </svg>
                </div>
              </div>
            )}
          </button>
        ))}
      </div>
    </div>
  );
};

export default ShapeLibrary;
