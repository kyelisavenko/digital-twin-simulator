import { Sensor, SimulationStatus, RunningScenario } from '../types';

interface DashboardProps {
  sensors: Sensor[];
  status: SimulationStatus | null;
  runningScenarios: RunningScenario[];
  onStartSimulation: () => void;
  onStopSimulation: () => void;
  actionLoading: boolean;
}

export default function Dashboard({
  sensors,
  status,
  runningScenarios,
  onStartSimulation,
  onStopSimulation,
  actionLoading,
}: DashboardProps) {
  const getQualityCounts = () => {
    const good = sensors.filter(s => s.quality === 0).length;
    const suspect = sensors.filter(s => s.quality === 1).length;
    const bad = sensors.filter(s => s.quality === 2).length;
    return { good, suspect, bad };
  };

  const qualityCounts = getQualityCounts();

  const formatUptime = (startedAt: string | null, tickMs: number, tickCount: number) => {
    if (!startedAt) return '—';
    const totalSeconds = Math.floor((tickCount * tickMs) / 1000);
    const hours = Math.floor(totalSeconds / 3600);
    const minutes = Math.floor((totalSeconds % 3600) / 60);
    const seconds = totalSeconds % 60;
    
    if (hours > 0) {
      return `${hours}h ${minutes}m ${seconds}s`;
    }
    if (minutes > 0) {
      return `${minutes}m ${seconds}s`;
    }
    return `${seconds}s`;
  };

  return (
    <div>
      {/* Stats Grid */}
      <div className="dashboard-grid">
        <div className={`stat-card ${status?.running ? 'success' : ''}`}>
          <div className="stat-value">{status?.running ? 'Running' : 'Stopped'}</div>
          <div className="stat-label">Simulation Status</div>
        </div>
        <div className="stat-card">
          <div className="stat-value">{sensors.length}</div>
          <div className="stat-label">Total Sensors</div>
        </div>
        <div className="stat-card success">
          <div className="stat-value">{qualityCounts.good}</div>
          <div className="stat-label">Good Quality</div>
        </div>
        <div className="stat-card warning">
          <div className="stat-value">{qualityCounts.suspect}</div>
          <div className="stat-label">Suspect Quality</div>
        </div>
        <div className="stat-card danger">
          <div className="stat-value">{qualityCounts.bad}</div>
          <div className="stat-label">Bad Quality</div>
        </div>
        <div className="stat-card">
          <div className="stat-value">{runningScenarios.length}</div>
          <div className="stat-label">Active Scenarios</div>
        </div>
      </div>

      {/* Quick Actions */}
      <div className="card">
        <div className="card-header">
          <h2>Quick Actions</h2>
        </div>
        <div className="control-panel">
          {status?.running ? (
            <button 
              className="btn btn-danger" 
              onClick={onStopSimulation}
              disabled={actionLoading}
            >
              {actionLoading ? 'Stopping...' : 'Stop Simulation'}
            </button>
          ) : (
            <button 
              className="btn btn-success" 
              onClick={onStartSimulation}
              disabled={actionLoading}
            >
              {actionLoading ? 'Starting...' : 'Start Simulation'}
            </button>
          )}
        </div>
      </div>

      {/* Simulation Info */}
      {status && (
        <div className="card">
          <div className="card-header">
            <h2>Simulation Info</h2>
          </div>
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(150px, 1fr))', gap: '1rem' }}>
            <div>
              <div style={{ color: '#888', fontSize: '0.8rem' }}>State</div>
              <div style={{ fontWeight: 600 }}>{status.state}</div>
            </div>
            <div>
              <div style={{ color: '#888', fontSize: '0.8rem' }}>Tick Rate</div>
              <div style={{ fontWeight: 600 }}>{status.tick_ms}ms ({(1000 / status.tick_ms).toFixed(1)} Hz)</div>
            </div>
            <div>
              <div style={{ color: '#888', fontSize: '0.8rem' }}>Tick Count</div>
              <div style={{ fontWeight: 600 }}>{status.tick_count.toLocaleString()}</div>
            </div>
            <div>
              <div style={{ color: '#888', fontSize: '0.8rem' }}>Uptime</div>
              <div style={{ fontWeight: 600 }}>
                {formatUptime(status.started_at, status.tick_ms, status.tick_count)}
              </div>
            </div>
            <div>
              <div style={{ color: '#888', fontSize: '0.8rem' }}>Sensors</div>
              <div style={{ fontWeight: 600 }}>{status.sensor_count}</div>
            </div>
            <div>
              <div style={{ color: '#888', fontSize: '0.8rem' }}>Active Scenarios</div>
              <div style={{ fontWeight: 600 }}>{status.active_scenario_count}</div>
            </div>
          </div>
        </div>
      )}

      {/* Running Scenarios */}
      {runningScenarios.length > 0 && (
        <div className="card">
          <div className="card-header">
            <h2>Active Scenarios</h2>
          </div>
          <div className="table-container">
            <table>
              <thead>
                <tr>
                  <th>Scenario</th>
                  <th>Targets</th>
                  <th>Started</th>
                  <th>Duration</th>
                </tr>
              </thead>
              <tbody>
                {runningScenarios.map((scenario) => (
                  <tr key={scenario.instance_id}>
                    <td>
                      <span className="badge badge-info">{scenario.scenario_type}</span>
                    </td>
                    <td>{scenario.affected_sensor_count} sensor(s)</td>
                    <td>{new Date(scenario.started_at).toLocaleTimeString()}</td>
                    <td>{scenario.ends_at ? new Date(scenario.ends_at).toLocaleTimeString() : 'Manual'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}

      {/* Recent Sensor Values */}
      <div className="card">
        <div className="card-header">
          <h2>Recent Sensor Values</h2>
        </div>
        <div className="table-container">
          <table>
            <thead>
              <tr>
                <th>Sensor</th>
                <th>Type</th>
                <th>Value</th>
                <th>Quality</th>
                <th>Last Update</th>
              </tr>
            </thead>
            <tbody>
              {sensors.slice(0, 10).map((sensor) => (
                <tr key={sensor.sensor_id}>
                  <td>
                    <div style={{ fontWeight: 500 }}>{sensor.name}</div>
                    <div style={{ fontSize: '0.75rem', color: '#666' }}>{sensor.sensor_id}</div>
                  </td>
                  <td>
                    <span className={`sensor-icon ${sensor.sensor_type}`}>
                      {getSensorIcon(sensor.sensor_type)}
                    </span>
                  </td>
                  <td>
                    <span className="sensor-value">
                      {formatValue(sensor.value)} {sensor.unit}
                    </span>
                  </td>
                  <td>
                    <span className={`badge ${getQualityBadgeClass(sensor.quality)}`}>
                      {getQualityLabel(sensor.quality)}
                    </span>
                  </td>
                  <td style={{ color: '#888', fontSize: '0.875rem' }}>
                    {new Date(sensor.timestamp).toLocaleTimeString()}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}

function getSensorIcon(type: string): string {
  switch (type) {
    case 'temperature': return '🌡️';
    case 'pressure': return '📊';
    case 'vibration': return '📳';
    case 'humidity': return '💧';
    case 'flow_rate': return '🌊';
    case 'digital_io': return '⚡';
    default: return '📡';
  }
}

function formatValue(value: number | boolean): string {
  if (typeof value === 'boolean') {
    return value ? 'ON' : 'OFF';
  }
  return value.toFixed(2);
}

function getQualityBadgeClass(quality: number): string {
  switch (quality) {
    case 0: return 'badge-success';
    case 1: return 'badge-warning';
    case 2: return 'badge-danger';
    default: return '';
  }
}

function getQualityLabel(quality: number): string {
  switch (quality) {
    case 0: return 'Good';
    case 1: return 'Suspect';
    case 2: return 'Bad';
    default: return 'Unknown';
  }
}
