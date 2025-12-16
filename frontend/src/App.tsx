import { useState, useCallback } from 'react';
import { useSensors, useSimulation, useScenarios, useHealth, useSSE } from './hooks';
import Dashboard from './components/Dashboard';
import SensorsPage from './components/SensorsPage';
import ScenariosPage from './components/ScenariosPage';
import ControlPage from './components/ControlPage';

type Tab = 'dashboard' | 'sensors' | 'scenarios' | 'control';

function App() {
  const [activeTab, setActiveTab] = useState<Tab>('dashboard');
  
  const { healthy, loading: healthLoading } = useHealth();
  const { sensors, loading: sensorsLoading, updateSensor, refresh: refreshSensors } = useSensors();
  const { status, actionLoading, start, stop, refresh: refreshStatus } = useSimulation();
  const { 
    definitions: scenarioDefs, 
    running: runningScenarios, 
    startScenario, 
    stopScenario,
    refresh: refreshScenarios 
  } = useScenarios();

  // Handle SSE updates - updateSensor merges with existing sensor data
  const handleSensorUpdate = useCallback((update: { sensor_id: string; value: number | boolean; quality: number; timestamp: string }) => {
    updateSensor(update as Sensor);
  }, [updateSensor]);

  // Enable SSE when simulation is running
  const { connected } = useSSE(handleSensorUpdate, status?.running ?? false);

  const renderContent = () => {
    switch (activeTab) {
      case 'dashboard':
        return (
          <Dashboard
            sensors={sensors}
            status={status}
            runningScenarios={runningScenarios}
            onStartSimulation={start}
            onStopSimulation={stop}
            actionLoading={actionLoading}
          />
        );
      case 'sensors':
        return (
          <SensorsPage
            sensors={sensors}
            loading={sensorsLoading}
            onRefresh={refreshSensors}
          />
        );
      case 'scenarios':
        return (
          <ScenariosPage
            sensors={sensors}
            definitions={scenarioDefs}
            running={runningScenarios}
            onStartScenario={startScenario}
            onStopScenario={stopScenario}
            onRefresh={refreshScenarios}
          />
        );
      case 'control':
        return (
          <ControlPage
            status={status}
            onStart={start}
            onStop={stop}
            onRefresh={() => { refreshStatus(); refreshSensors(); }}
            actionLoading={actionLoading}
          />
        );
    }
  };

  return (
    <div>
      <header className="app-header">
        <h1>🏭 Digital Twin Sensor Simulator</h1>
        <div style={{ display: 'flex', alignItems: 'center', gap: '1rem' }}>
          <div className="connection-status">
            <span 
              className={`connection-dot ${healthy && !healthLoading ? 'connected' : 'disconnected'}`} 
            />
            <span>{healthy ? 'Connected' : 'Disconnected'}</span>
            {status?.running && connected && (
              <span style={{ color: '#4caf50', marginLeft: '0.5rem' }}>● Live</span>
            )}
          </div>
          <nav className="nav-tabs">
            <button 
              className={activeTab === 'dashboard' ? 'active' : ''} 
              onClick={() => setActiveTab('dashboard')}
            >
              Dashboard
            </button>
            <button 
              className={activeTab === 'sensors' ? 'active' : ''} 
              onClick={() => setActiveTab('sensors')}
            >
              Sensors
            </button>
            <button 
              className={activeTab === 'scenarios' ? 'active' : ''} 
              onClick={() => setActiveTab('scenarios')}
            >
              Scenarios
            </button>
            <button 
              className={activeTab === 'control' ? 'active' : ''} 
              onClick={() => setActiveTab('control')}
            >
              Control
            </button>
          </nav>
        </div>
      </header>
      <main>
        {renderContent()}
      </main>
    </div>
  );
}

export default App;
