import { useState, useEffect, useCallback } from 'react';
import { 
  Sensor, 
  SimulationStatus, 
  ScenarioDefinition, 
  RunningScenario 
} from './types';
import * as api from './api';

// Hook for fetching sensors
export function useSensors() {
  const [sensors, setSensors] = useState<Sensor[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      const data = await api.getSensors();
      setSensors(data);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to fetch sensors');
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  // Update a single sensor value (for SSE updates)
  const updateSensor = useCallback((update: Sensor) => {
    setSensors(prev => 
      prev.map(s => 
        s.sensor_id === update.sensor_id 
          ? { ...s, value: update.value, quality: update.quality, timestamp: update.timestamp }
          : s
      )
    );
  }, []);

  return { sensors, loading, error, refresh, updateSensor };
}

// Hook for simulation status
export function useSimulation() {
  const [status, setStatus] = useState<SimulationStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [actionLoading, setActionLoading] = useState(false);

  const refresh = useCallback(async () => {
    try {
      const data = await api.getSimulationStatus();
      setStatus(data);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to fetch status');
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
    const interval = setInterval(refresh, 2000);
    return () => clearInterval(interval);
  }, [refresh]);

  const start = useCallback(async () => {
    setActionLoading(true);
    try {
      await api.startSimulation();
      await refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to start simulation');
    } finally {
      setActionLoading(false);
    }
  }, [refresh]);

  const stop = useCallback(async () => {
    setActionLoading(true);
    try {
      await api.stopSimulation();
      await refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to stop simulation');
    } finally {
      setActionLoading(false);
    }
  }, [refresh]);

  return { status, loading, error, actionLoading, start, stop, refresh };
}

// Hook for scenarios
export function useScenarios() {
  const [definitions, setDefinitions] = useState<ScenarioDefinition[]>([]);
  const [running, setRunning] = useState<RunningScenario[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      const [defs, run] = await Promise.all([
        api.getScenarios(),
        api.getRunningScenarios(),
      ]);
      setDefinitions(defs);
      setRunning(run);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to fetch scenarios');
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
    const interval = setInterval(refresh, 2000);
    return () => clearInterval(interval);
  }, [refresh]);

  const startScenario = useCallback(async (
    scenarioType: string,
    sensorIds: string[],
    durationMs?: number,
    params?: Record<string, unknown>
  ) => {
    try {
      await api.startScenario({
        scenario_type: scenarioType,
        targets: { type: 'by_sensor_ids', sensor_ids: sensorIds },
        duration_ms: durationMs,
        params: params || {},
      });
      await refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to start scenario');
      throw err;
    }
  }, [refresh]);

  const stopScenario = useCallback(async (instanceId: string) => {
    try {
      await api.stopScenario(instanceId);
      await refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to stop scenario');
      throw err;
    }
  }, [refresh]);

  return { definitions, running, loading, error, refresh, startScenario, stopScenario };
}

// Hook for health check
export function useHealth() {
  const [healthy, setHealthy] = useState<boolean>(false);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const check = async () => {
      try {
        await api.checkHealth();
        setHealthy(true);
      } catch {
        setHealthy(false);
      } finally {
        setLoading(false);
      }
    };

    check();
    const interval = setInterval(check, 5000);
    return () => clearInterval(interval);
  }, []);

  return { healthy, loading };
}

// Hook for SSE connection
export function useSSE(onUpdate: (sensor: Sensor) => void, enabled: boolean) {
  const [connected, setConnected] = useState(false);

  useEffect(() => {
    if (!enabled) {
      setConnected(false);
      return;
    }

    const cleanup = api.subscribeToSensorUpdates(
      (sensor) => {
        setConnected(true);
        onUpdate(sensor);
      },
      () => {
        setConnected(false);
      }
    );

    return cleanup;
  }, [enabled, onUpdate]);

  return { connected };
}
