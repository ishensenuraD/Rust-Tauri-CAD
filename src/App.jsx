import React from 'react';
import { useSelector } from 'react-redux';
import ShapeLibrary from './components/ShapeLibrary/ShapeLibrary';
import ShapeEditor from './components/ShapeEditor/ShapeEditor';
import Canvas from './components/Canvas/Canvas';
import './App.css';

function App() {
  const { currentShape, selectedShapeType } = useSelector((state) => state.shape);

  return (
    <main className="min-h-screen bg-gradient-to-br from-cad-white via-cad-blue-50/30 to-cad-white p-4 lg:p-6">
      <div className="max-w-7xl mx-auto">
        <header className="mb-6 lg:mb-8 bg-gradient-to-r from-cad-blue-800 via-cad-blue-700 to-cad-blue-800 rounded-2xl p-6 shadow-cad-xl relative overflow-hidden">
          <div className="absolute top-0 right-0 w-32 h-32 bg-cad-blue-600/20 rounded-full blur-3xl"></div>
          <div className="absolute bottom-0 left-0 w-24 h-24 bg-cad-blue-400/20 rounded-full blur-2xl"></div>
          <div className="relative z-10">
            <h1 className="text-2xl lg:text-3xl font-bold text-white mb-2 tracking-tight">
              Tauri CAD Shape Designer
            </h1>
            <p className="text-cad-blue-100 text-sm lg:text-base">
              Design parametric shapes with real-time preview
            </p>
          </div>
        </header>
        
        <div className="grid grid-cols-1 xl:grid-cols-4 gap-4 lg:gap-6">
          {/* Left Sidebar - Shape Library */}
          <div className="xl:col-span-1">
            <div className="space-y-4">
              <ShapeLibrary />
              <ShapeEditor />
            </div>
          </div>
          
          {/* Main Content Area - Canvas */}
          <div className="xl:col-span-3">
            <div className="bg-white/80 backdrop-blur-sm rounded-2xl shadow-cad-lg border border-cad-border/50 p-4 lg:p-6">
              <div className="flex items-center justify-between mb-4">
                <h2 className="text-lg lg:text-xl font-semibold text-cad-dark flex items-center">
                  <div className="w-2 h-2 bg-cad-blue-500 rounded-full mr-3 animate-pulse-slow"></div>
                  Shape Preview
                </h2>
                <div className="flex items-center space-x-3">
                  <span className="text-sm text-cad-gray font-medium">Shape:</span>
                  <span className="px-4 py-2 bg-gradient-to-r from-cad-blue-500 to-cad-blue-600 text-white text-xs font-semibold rounded-full shadow-cad-md border border-cad-blue-700/50 backdrop-blur-sm">
                    {selectedShapeType.charAt(0).toUpperCase() + selectedShapeType.slice(1)}
                  </span>
                </div>
              </div>
              
              <Canvas />
            </div>
          </div>
        </div>
      </div>
    </main>
  );
}

export default App;
