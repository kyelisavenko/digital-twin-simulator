// API Types
export interface Sensor {
  sensor_id: string;
  sensor_type: SensorType;
  name: string;
  value: number | boolean;
  quality: number;
  unit: string;
  timestamp: string;
  site?: string;
  area?: string;
}

export type SensorType = 
  | 'temperature'
  | 'pressure'
  | 'vibration'
  | 'digital_io'
  | 'humidity'
  | 'flow_rate';

export interface SimulationStatus {
  running: boolean;
  state: string;
  tick_ms: number;
  started_at: string | null;
  tick_count: number;
  sensor_count: number;
  active_scenario_count: number;
}

export interface ScenarioDefinition {
  scenario_id: string;
  name: string;
  description: string;
  scenario_type: string;
  default_params: Record<string, unknown>;
}

export interface ScenarioParameter {
  name: string;
  param_type: string;
  default_value: number | string | boolean;
  description: string;
}

export interface RunningScenario {
  instance_id: string;
  scenario_type: string;
  started_at: string;
  ends_at?: string;
  affected_sensor_count: number;
}

export interface StartScenarioRequest {
  scenario_type: string;
  targets: ScenarioTarget;
  params: Record<string, unknown>;
  duration_ms?: number;
}

export interface ScenarioTarget {
  type: 'all' | 'by_sensor_ids' | 'by_sensor_type';
  sensor_ids?: string[];
  sensor_type?: SensorType;
}

export interface SeriesDataPoint {
  timestamp: string;
  value: number;
  quality: number;
}

export interface HealthResponse {
  status: string;
}

export interface ApiError {
  error: string;
}
