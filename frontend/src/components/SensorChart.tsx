import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer } from 'recharts';
import { SeriesDataPoint } from '../types';

interface SensorChartProps {
  data: SeriesDataPoint[];
  unit: string;
}

export default function SensorChart({ data, unit }: SensorChartProps) {
  const chartData = data.map(point => ({
    ...point,
    time: new Date(point.timestamp).toLocaleTimeString(),
    displayValue: point.value,
  }));

  return (
    <ResponsiveContainer width="100%" height="100%">
      <LineChart data={chartData} margin={{ top: 5, right: 5, left: -20, bottom: 5 }}>
        <CartesianGrid strokeDasharray="3 3" stroke="#333" />
        <XAxis 
          dataKey="time" 
          stroke="#888"
          tick={{ fontSize: 10 }}
          interval="preserveStartEnd"
        />
        <YAxis 
          stroke="#888"
          tick={{ fontSize: 10 }}
          domain={['auto', 'auto']}
        />
        <Tooltip
          contentStyle={{
            background: '#16213e',
            border: '1px solid #333',
            borderRadius: '4px',
          }}
          labelStyle={{ color: '#888' }}
          formatter={(value: number) => [`${value.toFixed(2)} ${unit}`, 'Value']}
        />
        <Line
          type="monotone"
          dataKey="displayValue"
          stroke="#4fc3f7"
          strokeWidth={2}
          dot={false}
          activeDot={{ r: 4, fill: '#4fc3f7' }}
        />
      </LineChart>
    </ResponsiveContainer>
  );
}
