import { useState } from 'react';
import { Sensor, ScenarioDefinition, RunningScenario } from '../types';

interface ScenariosPageProps {
  sensors: Sensor[];
  definitions: ScenarioDefinition[];
  running: RunningScenario[];
  onStartScenario: (
    scenarioId: string,
    sensorIds: string[],
    durationMs?: number,
    params?: Record<string, unknown>
  ) => Promise<void>;
  onStopScenario: (instanceId: string) => Promise<void>;
  onRefresh: () => void;
}

export default function ScenariosPage({
  sensors,
  definitions,
  running,
  onStartScenario,
  onStopScenario,
  onRefresh,
}: ScenariosPageProps) {
  const [selectedScenario, setSelectedScenario] = useState<string | null>(null);
  const [selectedSensors, setSelectedSensors] = useState<string[]>([]);
  const [duration, setDuration] = useState<number>(60);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const selectedDef = definitions.find(d => d.scenario_id === selectedScenario);

  const handleToggleSensor = (sensorId: string) => {
    setSelectedSensors(prev =>
      prev.includes(sensorId)
        ? prev.filter(id => id !== sensorId)
        : [...prev, sensorId]
    );
  };

  const handleSelectAll = () => {
    // Select all sensors (filtering by type can be added based on scenario_type)
    setSelectedSensors(sensors.map(s => s.sensor_id));
  };

  const handleDeselectAll = () => {
    setSelectedSensors([]);
  };

  const handleStart = async () => {
    if (!selectedScenario || selectedSensors.length === 0 || !selectedDef) return;

    setLoading(true);
    setError(null);
    try {
      // Pass scenario_type and default_params to the API
      await onStartScenario(
        selectedDef.scenario_type, 
        selectedSensors, 
        duration * 1000,
        selectedDef.default_params
      );
      setSelectedScenario(null);
      setSelectedSensors([]);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to start scenario');
    } finally {
      setLoading(false);
    }
  };

  const handleStop = async (instanceId: string) => {
    setLoading(true);
    try {
      await onStopScenario(instanceId);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to stop scenario');
    } finally {
      setLoading(false);
    }
  };

  // Show all sensors (scenario type compatibility handled by backend)
  const applicableSensors = sensors;

  return (
    <div>
      {error && (
        <div className="alert alert-error">
          {error}
          <button 
            onClick={() => setError(null)} 
            style={{ float: 'right', background: 'transparent', border: 'none', color: 'inherit', cursor: 'pointer' }}
          >
            ×
          </button>
        </div>
      )}

      {/* Running Scenarios */}
      <div className="card">
        <div className="card-header">
          <h2>Running Scenarios ({running.length})</h2>
          <button className="btn btn-secondary" onClick={onRefresh}>
            Refresh
          </button>
        </div>
        {running.length > 0 ? (
          <div className="table-container">
            <table>
              <thead>
                <tr>
                  <th>Scenario</th>
                  <th>Targets</th>
                  <th>Started</th>
                  <th>Duration</th>
                  <th>Actions</th>
                </tr>
              </thead>
              <tbody>
                {running.map(scenario => (
                  <tr key={scenario.instance_id}>
                    <td>
                      <span className="badge badge-info">{scenario.scenario_type}</span>
                    </td>
                    <td>
                      <span style={{ fontSize: '0.875rem' }}>
                        {scenario.affected_sensor_count} sensor(s)
                      </span>
                    </td>
                    <td>{new Date(scenario.started_at).toLocaleTimeString()}</td>
                    <td>{scenario.ends_at ? new Date(scenario.ends_at).toLocaleTimeString() : 'Manual'}</td>
                    <td>
                      <button
                        className="btn btn-danger"
                        onClick={() => handleStop(scenario.instance_id)}
                        disabled={loading}
                      >
                        Stop
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        ) : (
          <div style={{ textAlign: 'center', color: '#888', padding: '2rem' }}>
            No scenarios currently running
          </div>
        )}
      </div>

      {/* Start New Scenario */}
      <div className="card">
        <div className="card-header">
          <h2>Start New Scenario</h2>
        </div>

        {/* Scenario Selection */}
        <div style={{ marginBottom: '1.5rem' }}>
          <h3 style={{ fontSize: '0.9rem', color: '#888', marginBottom: '0.75rem' }}>
            1. Select Scenario Type
          </h3>
          <div className="scenario-grid">
            {definitions.map(def => (
              <div
                key={def.scenario_id}
                className={`scenario-card ${selectedScenario === def.scenario_id ? 'selected' : ''}`}
                onClick={() => {
                  setSelectedScenario(def.scenario_id);
                  setSelectedSensors([]);
                }}
              >
                <h4>{def.name}</h4>
                <p>{def.description}</p>
                <div style={{ marginTop: '0.5rem' }}>
                  <span
                    className="badge badge-info"
                    style={{ marginRight: '0.25rem', marginBottom: '0.25rem' }}
                  >
                    {def.scenario_type}
                  </span>
                </div>
              </div>
            ))}
          </div>
        </div>

        {/* Sensor Selection */}
        {selectedScenario && (
          <div style={{ marginBottom: '1.5rem' }}>
            <h3 style={{ fontSize: '0.9rem', color: '#888', marginBottom: '0.75rem' }}>
              2. Select Target Sensors ({selectedSensors.length} selected)
            </h3>
            <div style={{ marginBottom: '0.75rem' }}>
              <button className="btn btn-secondary" onClick={handleSelectAll} style={{ marginRight: '0.5rem' }}>
                Select All ({applicableSensors.length})
              </button>
              <button className="btn btn-secondary" onClick={handleDeselectAll}>
                Deselect All
              </button>
            </div>
            <div style={{ maxHeight: '200px', overflow: 'auto', border: '1px solid #333', borderRadius: '4px', padding: '0.5rem' }}>
              {applicableSensors.map(sensor => (
                <label
                  key={sensor.sensor_id}
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    gap: '0.5rem',
                    padding: '0.5rem',
                    cursor: 'pointer',
                    borderRadius: '4px',
                    background: selectedSensors.includes(sensor.sensor_id) ? 'rgba(79, 195, 247, 0.1)' : 'transparent',
                  }}
                >
                  <input
                    type="checkbox"
                    checked={selectedSensors.includes(sensor.sensor_id)}
                    onChange={() => handleToggleSensor(sensor.sensor_id)}
                  />
                  <span style={{ fontWeight: 500 }}>{sensor.name}</span>
                  <span style={{ color: '#888', fontSize: '0.8rem' }}>({sensor.sensor_type})</span>
                </label>
              ))}
            </div>
          </div>
        )}

        {/* Duration & Start */}
        {selectedScenario && selectedSensors.length > 0 && (
          <div>
            <h3 style={{ fontSize: '0.9rem', color: '#888', marginBottom: '0.75rem' }}>
              3. Set Duration & Start
            </h3>
            <div style={{ display: 'flex', alignItems: 'center', gap: '1rem' }}>
              <div className="form-group" style={{ margin: 0 }}>
                <label>Duration (seconds)</label>
                <input
                  type="number"
                  value={duration}
                  onChange={e => setDuration(Number(e.target.value))}
                  min={5}
                  max={3600}
                  style={{ width: '120px' }}
                />
              </div>
              <button
                className="btn btn-success"
                onClick={handleStart}
                disabled={loading}
                style={{ marginTop: '1.5rem' }}
              >
                {loading ? 'Starting...' : `Start ${selectedDef?.name || 'Scenario'}`}
              </button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
