import { 
  Sensor, 
  SimulationStatus, 
  ScenarioDefinition, 
  RunningScenario, 
  StartScenarioRequest,
  SeriesDataPoint,
  HealthResponse 
} from './types';

const API_BASE = '/api';

// Get default API key from localStorage or use 'dev-api-key'
const getApiKey = (): string => {
  return localStorage.getItem('api_key') || 'dev-api-key';
};

// Set API key
export const setApiKey = (key: string): void => {
  localStorage.setItem('api_key', key);
};

// Helper for API calls
async function apiFetch<T>(
  endpoint: string,
  options: RequestInit = {}
): Promise<T> {
  const response = await fetch(`${API_BASE}${endpoint}`, {
    ...options,
    headers: {
      'Content-Type': 'application/json',
      'X-API-Key': getApiKey(),
      ...options.headers,
    },
  });

  if (!response.ok) {
    const error = await response.json().catch(() => ({ error: response.statusText }));
    throw new Error(error.error || `API error: ${response.status}`);
  }

  return response.json();
}

// Health check
export async function checkHealth(): Promise<HealthResponse> {
  return apiFetch<HealthResponse>('/health');
}

// Sensors
export async function getSensors(): Promise<Sensor[]> {
  return apiFetch<Sensor[]>('/sensors');
}

export async function getSensorLatest(sensorId: string): Promise<Sensor> {
  return apiFetch<Sensor>(`/sensors/${sensorId}/latest`);
}

export async function getSensorSeries(
  sensorId: string,
  range: string = '15m',
  interval: string = '5s'
): Promise<SeriesDataPoint[]> {
  return apiFetch<SeriesDataPoint[]>(
    `/sensors/${sensorId}/series?range=${range}&interval=${interval}`
  );
}

// Simulation control
export async function getSimulationStatus(): Promise<SimulationStatus> {
  return apiFetch<SimulationStatus>('/sim/status');
}

export async function startSimulation(): Promise<{ message: string }> {
  return apiFetch<{ message: string }>('/sim/start', { method: 'POST' });
}

export async function stopSimulation(): Promise<{ message: string }> {
  return apiFetch<{ message: string }>('/sim/stop', { method: 'POST' });
}

// Scenarios
export async function getScenarios(): Promise<ScenarioDefinition[]> {
  return apiFetch<ScenarioDefinition[]>('/scenarios');
}

export async function getRunningScenarios(): Promise<RunningScenario[]> {
  return apiFetch<RunningScenario[]>('/scenarios/running');
}

export async function startScenario(
  request: StartScenarioRequest
): Promise<{ message: string; instance_id: string }> {
  return apiFetch<{ message: string; instance_id: string }>('/scenarios/start', {
    method: 'POST',
    body: JSON.stringify(request),
  });
}

export async function stopScenario(
  instanceId: string
): Promise<{ message: string }> {
  return apiFetch<{ message: string }>('/scenarios/stop', {
    method: 'POST',
    body: JSON.stringify({ instance_id: instanceId }),
  });
}

// SSE Stream
export function subscribeToSensorUpdates(
  onUpdate: (sensor: Sensor) => void,
  onError?: (error: Event) => void
): () => void {
  const eventSource = new EventSource(`${API_BASE}/stream/latest?api_key=${getApiKey()}`);
  
  // Listen to named 'sensor_update' events from the backend
  eventSource.addEventListener('sensor_update', (event) => {
    try {
      const data = JSON.parse(event.data);
      onUpdate(data);
    } catch (e) {
      console.error('Failed to parse SSE message:', e);
    }
  });

  // Also listen to generic messages (fallback)
  eventSource.onmessage = (event) => {
    try {
      const data = JSON.parse(event.data);
      onUpdate(data);
    } catch (e) {
      console.error('Failed to parse SSE message:', e);
    }
  };

  eventSource.onerror = (error) => {
    console.error('SSE error:', error);
    if (onError) {
      onError(error);
    }
  };

  // Return cleanup function
  return () => {
    eventSource.close();
  };
}
