import { useState } from 'react';
import { Sensor, SeriesDataPoint } from '../types';
import { getSensorSeries } from '../api';
import SensorChart from './SensorChart';

interface SensorsPageProps {
  sensors: Sensor[];
  loading: boolean;
  onRefresh: () => void;
}

export default function SensorsPage({ sensors, loading, onRefresh }: SensorsPageProps) {
  const [selectedSensor, setSelectedSensor] = useState<string | null>(null);
  const [seriesData, setSeriesData] = useState<SeriesDataPoint[]>([]);
  const [seriesLoading, setSeriesLoading] = useState(false);
  const [seriesRange, setSeriesRange] = useState('15m');

  const handleSelectSensor = async (sensorId: string) => {
    setSelectedSensor(sensorId);
    setSeriesLoading(true);
    try {
      const data = await getSensorSeries(sensorId, seriesRange, '5s');
      setSeriesData(data);
    } catch (err) {
      console.error('Failed to fetch series data:', err);
      setSeriesData([]);
    } finally {
      setSeriesLoading(false);
    }
  };

  const handleRangeChange = async (range: string) => {
    setSeriesRange(range);
    if (selectedSensor) {
      setSeriesLoading(true);
      try {
        const data = await getSensorSeries(selectedSensor, range, '5s');
        setSeriesData(data);
      } catch (err) {
        console.error('Failed to fetch series data:', err);
      } finally {
        setSeriesLoading(false);
      }
    }
  };

  const selected = sensors.find(s => s.sensor_id === selectedSensor);

  if (loading) {
    return (
      <div className="loading">
        <div className="spinner" />
        Loading sensors...
      </div>
    );
  }

  return (
    <div style={{ display: 'grid', gridTemplateColumns: '1fr 400px', gap: '1rem' }}>
      {/* Sensors Table */}
      <div className="card">
        <div className="card-header">
          <h2>Sensors ({sensors.length})</h2>
          <button className="btn btn-secondary" onClick={onRefresh}>
            Refresh
          </button>
        </div>
        <div className="table-container">
          <table>
            <thead>
              <tr>
                <th>Name</th>
                <th>Type</th>
                <th>Value</th>
                <th>Quality</th>
                <th>Location</th>
                <th>Last Update</th>
              </tr>
            </thead>
            <tbody>
              {sensors.map((sensor) => (
                <tr 
                  key={sensor.sensor_id}
                  onClick={() => handleSelectSensor(sensor.sensor_id)}
                  style={{ 
                    cursor: 'pointer',
                    background: selectedSensor === sensor.sensor_id ? 'rgba(79, 195, 247, 0.1)' : undefined
                  }}
                >
                  <td>
                    <div style={{ fontWeight: 500 }}>{sensor.name}</div>
                    <div style={{ fontSize: '0.75rem', color: '#666' }}>{sensor.sensor_id}</div>
                  </td>
                  <td>
                    <div className="sensor-type">
                      <span className={`sensor-icon ${sensor.sensor_type}`}>
                        {getSensorIcon(sensor.sensor_type)}
                      </span>
                      {sensor.sensor_type}
                    </div>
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
                  <td style={{ color: '#888' }}>
                    {sensor.site || '—'}{sensor.area ? ` / ${sensor.area}` : ''}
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

      {/* Sensor Detail Panel */}
      <div className="card">
        <div className="card-header">
          <h2>Sensor Detail</h2>
        </div>
        {selected ? (
          <div>
            <div style={{ marginBottom: '1rem' }}>
              <h3 style={{ margin: '0 0 0.25rem' }}>{selected.name}</h3>
              <div style={{ color: '#888', fontSize: '0.875rem' }}>{selected.sensor_id}</div>
            </div>

            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '1rem', marginBottom: '1rem' }}>
              <div>
                <div style={{ color: '#888', fontSize: '0.8rem' }}>Type</div>
                <div style={{ fontWeight: 500 }}>{selected.sensor_type}</div>
              </div>
              <div>
                <div style={{ color: '#888', fontSize: '0.8rem' }}>Unit</div>
                <div style={{ fontWeight: 500 }}>{selected.unit}</div>
              </div>
              <div>
                <div style={{ color: '#888', fontSize: '0.8rem' }}>Current Value</div>
                <div className="sensor-value" style={{ fontSize: '1.5rem' }}>
                  {formatValue(selected.value)} {selected.unit}
                </div>
              </div>
              <div>
                <div style={{ color: '#888', fontSize: '0.8rem' }}>Quality</div>
                <span className={`badge ${getQualityBadgeClass(selected.quality)}`}>
                  {getQualityLabel(selected.quality)}
                </span>
              </div>
            </div>

            {/* Time Range Selector */}
            <div style={{ marginBottom: '1rem' }}>
              <div style={{ color: '#888', fontSize: '0.8rem', marginBottom: '0.5rem' }}>Time Range</div>
              <div style={{ display: 'flex', gap: '0.5rem' }}>
                {['5m', '15m', '30m', '1h'].map(range => (
                  <button
                    key={range}
                    className={`btn ${seriesRange === range ? 'btn-primary' : 'btn-secondary'}`}
                    onClick={() => handleRangeChange(range)}
                  >
                    {range}
                  </button>
                ))}
              </div>
            </div>

            {/* Chart */}
            <div style={{ height: '200px' }}>
              {seriesLoading ? (
                <div className="loading">
                  <div className="spinner" />
                  Loading chart...
                </div>
              ) : seriesData.length > 0 ? (
                <SensorChart data={seriesData} unit={selected.unit} />
              ) : (
                <div style={{ textAlign: 'center', color: '#888', paddingTop: '2rem' }}>
                  No data available for the selected time range
                </div>
              )}
            </div>
          </div>
        ) : (
          <div style={{ textAlign: 'center', color: '#888', padding: '2rem' }}>
            Select a sensor to view details
          </div>
        )}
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
