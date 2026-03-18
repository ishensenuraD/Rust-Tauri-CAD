import React from 'react';
import { useSelector } from 'react-redux';
import ShapeLibrary from './components/ShapeLibrary/ShapeLibrary';
import ShapeEditor from './components/ShapeEditor/ShapeEditor';
import Canvas from './components/Canvas/Canvas';
import './App.css';

function App() {
  const { currentShape, selectedShapeType } = useSelector((state) => state.shape);

  return (
    <main className="min-h-screen bg-gradient-to-br from-cad-white via-cad-blue-50/30 to-cad-white p-3 lg:p-6 xl:p-8">
      <div className="max-w-8xl mx-auto">
        <header 
          className="mb-6 lg:mb-8 bg-gradient-to-r from-cad-blue-800 via-cad-blue-700 to-cad-blue-800 rounded-2xl p-5 lg:p-6 shadow-cad-xl relative overflow-hidden border border-cad-blue-900/20"
          style={{ background: 'linear-gradient(to right, #1e40af, #1d4ed8, #1e40af)' }}
        >
          <div className="absolute top-0 right-0 w-32 h-32 bg-cad-blue-600/20 rounded-full blur-3xl animate-pulse-slow"></div>
          <div className="absolute bottom-0 left-0 w-24 h-24 bg-cad-blue-400/20 rounded-full blur-2xl animate-pulse-slow" style={{ animationDelay: '1s' }}></div>
          <div className="relative z-10">
            <h1 className="text-2xl lg:text-3xl xl:text-4xl font-bold text-white mb-2 tracking-tight flex items-center">
              <div className="w-4 h-4 bg-cad-blue-300 rounded-full mr-3 animate-pulse shadow-cad-lg"></div>
              Tauri CAD Shape Designer
            </h1>
            <p className="text-cad-blue-100 text-sm lg:text-base xl:text-lg">
              Design parametric shapes with real-time preview
            </p>
          </div>
        </header>
        
        <div className="grid grid-cols-1 lg:grid-cols-4 xl:grid-cols-5 gap-4 lg:gap-6">
          {/* Left Sidebar - Shape Library */}
          <div className="lg:col-span-1 xl:col-span-1">
            <div className="space-y-4 lg:space-y-6">
              <ShapeLibrary />
              <ShapeEditor />
            </div>
          </div>
          
          {/* Main Content Area - Canvas */}
          <div className="lg:col-span-3 xl:col-span-4">
            <div className="bg-white/85 backdrop-blur-sm rounded-2xl shadow-cad-lg border border-cad-border/50 p-4 lg:p-6 xl:p-8 hover:bg-white/90 transition-all duration-300 hover:shadow-cad-xl hover:border-cad-blue-200/50">
              <div className="flex flex-col sm:flex-row items-start sm:items-center justify-between mb-4 lg:mb-6 gap-3">
                <h2 className="text-lg lg:text-xl xl:text-2xl font-semibold text-cad-dark flex items-center">
                  <div className="w-2 h-2 lg:w-3 lg:h-3 bg-cad-blue-500 rounded-full mr-3 animate-pulse-slow shadow-cad-md"></div>
                  Shape Preview
                </h2>
                <div className="flex items-center space-x-3">
                  <span className="text-sm text-cad-gray font-medium">Shape:</span>
                  <span className="px-4 py-2 bg-gradient-to-r from-cad-blue-500 to-cad-blue-600 text-white text-xs font-semibold rounded-full shadow-cad-md border border-cad-blue-700/50 backdrop-blur-sm hover:from-cad-blue-600 hover:to-cad-blue-700 transition-all duration-300 hover:shadow-cad-lg hover:scale-105">
                    {selectedShapeType.charAt(0).toUpperCase() + selectedShapeType.slice(1)}
                  </span>
                </div>
              </div>
              
              <div className="w-full h-full min-h-[500px] lg:min-h-[600px] xl:min-h-[700px]">
                <Canvas />
              </div>
            </div>
          </div>
        </div>
      </div>
    </main>
  );
}

export default App;
