import { SimulationStatus } from '../types';

interface ControlPageProps {
  status: SimulationStatus | null;
  onStart: () => void;
  onStop: () => void;
  onRefresh: () => void;
  actionLoading: boolean;
}

export default function ControlPage({
  status,
  onStart,
  onStop,
  onRefresh,
  actionLoading,
}: ControlPageProps) {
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
      {/* Simulation Control */}
      <div className="card">
        <div className="card-header">
          <h2>Simulation Control</h2>
          <button className="btn btn-secondary" onClick={onRefresh}>
            Refresh Status
          </button>
        </div>
        
        <div style={{ textAlign: 'center', padding: '2rem' }}>
          <div style={{ 
            fontSize: '4rem', 
            marginBottom: '1rem',
            color: status?.running ? '#4caf50' : '#888'
          }}>
            {status?.running ? '▶️' : '⏹️'}
          </div>
          <h3 style={{ margin: '0 0 1rem', fontSize: '1.5rem' }}>
            Simulation is {status?.running ? 'Running' : 'Stopped'}
          </h3>
          
          <div className="control-panel" style={{ justifyContent: 'center' }}>
            {status?.running ? (
              <button
                className="btn btn-danger"
                onClick={onStop}
                disabled={actionLoading}
                style={{ fontSize: '1rem', padding: '0.75rem 2rem' }}
              >
                {actionLoading ? 'Stopping...' : 'Stop Simulation'}
              </button>
            ) : (
              <button
                className="btn btn-success"
                onClick={onStart}
                disabled={actionLoading}
                style={{ fontSize: '1rem', padding: '0.75rem 2rem' }}
              >
                {actionLoading ? 'Starting...' : 'Start Simulation'}
              </button>
            )}
          </div>
        </div>
      </div>

      {/* Status Details */}
      {status && (
        <div className="card">
          <div className="card-header">
            <h2>Status Details</h2>
          </div>
          <div className="table-container">
            <table>
              <tbody>
                <tr>
                  <td style={{ fontWeight: 500, color: '#888' }}>State</td>
                  <td>
                    <span className={`badge ${status.running ? 'badge-success' : 'badge-warning'}`}>
                      {status.state}
                    </span>
                  </td>
                </tr>
                <tr>
                  <td style={{ fontWeight: 500, color: '#888' }}>Tick Rate</td>
                  <td>{status.tick_ms}ms ({(1000 / status.tick_ms).toFixed(1)} Hz)</td>
                </tr>
                <tr>
                  <td style={{ fontWeight: 500, color: '#888' }}>Tick Count</td>
                  <td>{status.tick_count.toLocaleString()}</td>
                </tr>
                <tr>
                  <td style={{ fontWeight: 500, color: '#888' }}>Uptime</td>
                  <td>{formatUptime(status.started_at, status.tick_ms, status.tick_count)}</td>
                </tr>
                <tr>
                  <td style={{ fontWeight: 500, color: '#888' }}>Started At</td>
                  <td>
                    {status.started_at 
                      ? new Date(status.started_at).toLocaleString() 
                      : '—'}
                  </td>
                </tr>
                <tr>
                  <td style={{ fontWeight: 500, color: '#888' }}>Sensor Count</td>
                  <td>{status.sensor_count}</td>
                </tr>
                <tr>
                  <td style={{ fontWeight: 500, color: '#888' }}>Active Scenarios</td>
                  <td>{status.active_scenario_count}</td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
      )}

      {/* Configuration Info */}
      <div className="card">
        <div className="card-header">
          <h2>Configuration</h2>
        </div>
        <div className="table-container">
          <table>
            <tbody>
              <tr>
                <td style={{ fontWeight: 500, color: '#888' }}>API Endpoint</td>
                <td>/api</td>
              </tr>
              <tr>
                <td style={{ fontWeight: 500, color: '#888' }}>SSE Stream</td>
                <td>/api/stream/latest</td>
              </tr>
              <tr>
                <td style={{ fontWeight: 500, color: '#888' }}>API Key Header</td>
                <td>X-API-Key</td>
              </tr>
            </tbody>
          </table>
        </div>
        <div style={{ marginTop: '1rem' }}>
          <div className="form-group">
            <label>API Key</label>
            <input
              type="text"
              defaultValue={localStorage.getItem('api_key') || 'test-key'}
              onChange={(e) => localStorage.setItem('api_key', e.target.value)}
              placeholder="Enter API key"
            />
          </div>
        </div>
      </div>

      {/* Help */}
      <div className="card">
        <div className="card-header">
          <h2>Help</h2>
        </div>
        <div style={{ color: '#888', lineHeight: 1.6 }}>
          <p><strong>Starting the Simulation:</strong> Click "Start Simulation" to begin generating sensor data. The simulation will produce readings at the configured tick rate (default: 1Hz).</p>
          <p><strong>Stopping the Simulation:</strong> Click "Stop Simulation" to halt data generation. Existing data will remain in InfluxDB.</p>
          <p><strong>Scenarios:</strong> Use the Scenarios tab to inject faults like spikes, drifts, or dropouts into sensor readings.</p>
          <p><strong>Real-time Updates:</strong> When the simulation is running, the dashboard receives live updates via Server-Sent Events (SSE).</p>
        </div>
      </div>
    </div>
  );
}
