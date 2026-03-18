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
    <div className="bg-white/85 backdrop-blur-lg rounded-2xl shadow-cad-xl border border-cad-border/40 p-5 hover:bg-white/90 transition-all duration-300 hover:shadow-cad-2xl hover:border-cad-blue-200/50 relative overflow-hidden">
      <div className="absolute inset-0 bg-gradient-to-br from-cad-blue-50/20 via-transparent to-cad-blue-100/10 pointer-events-none"></div>
      <h3 className="text-lg font-semibold text-cad-dark mb-5 flex items-center relative z-10">
        <div className="w-3 h-3 bg-gradient-to-r from-cad-blue-400 to-cad-blue-600 rounded-full mr-3 shadow-cad-md animate-pulse-slow"></div>
        Shape Library
      </h3>
      <div className="space-y-3 relative z-10">
        {shapeButtons.map((shape) => (
          <button
            key={shape.type}
            onClick={() => handleShapeSelect(shape.type)}
            className={`w-full flex items-center space-x-4 px-4 py-3.5 rounded-xl transition-all duration-300 border relative overflow-hidden group backdrop-blur-sm ${
              selectedShapeType === shape.type
                ? 'bg-gradient-to-r from-cad-blue-600 to-cad-blue-700 text-white border-cad-blue-800 shadow-cad-lg transform scale-[1.02] hover:scale-[1.03] hover:shadow-cad-xl'
                : 'bg-white/60 hover:bg-cad-blue-50/80 text-cad-dark border-cad-border/40 hover:border-cad-blue-300/60 hover:shadow-cad-md hover:transform hover:scale-[1.01] hover:-translate-y-0.5 hover:backdrop-blur-md'
            }`}
            style={selectedShapeType === shape.type ? {
              background: 'linear-gradient(to right, #2563eb, #1d4ed8)',
              color: 'white',
              borderColor: '#1e40af'
            } : {}}
          >
            {selectedShapeType === shape.type && (
              <div className="absolute inset-0 bg-gradient-to-r from-cad-blue-400/20 to-cad-blue-600/20 animate-pulse-slow"></div>
            )}
            {selectedShapeType !== shape.type && (
              <div className="absolute inset-0 bg-gradient-to-r from-transparent via-cad-blue-50/30 to-transparent opacity-0 group-hover:opacity-100 transition-opacity duration-300"></div>
            )}
            <span className="text-2xl filter transition-all duration-300 group-hover:scale-110 group-hover:rotate-6 relative z-10 drop-shadow-sm">
              {shape.icon}
            </span>
            <span className="font-medium text-sm relative z-10">{shape.label}</span>
            {selectedShapeType === shape.type && (
              <div className="absolute right-3 top-1/2 transform -translate-y-1/2">
                <div className="w-5 h-5 bg-white/30 rounded-full flex items-center justify-center animate-pulse">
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
