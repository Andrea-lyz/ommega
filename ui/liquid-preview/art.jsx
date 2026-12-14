export const palettes = [
  {name: '石墨', ink: '#111113', night: '#f7f7f8', dot: '#29292d', light: '#92929d'},
  {name: '冰川蓝', ink: '#135bc8', night: '#88bcff', dot: '#3284f4', light: '#68b8fc'},
  {name: '薄荷青', ink: '#007363', night: '#72dcca', dot: '#21ae95', light: '#50cbb0'},
  {name: '日落橙', ink: '#b93e19', night: '#ffad86', dot: '#f57348', light: '#ff996c'}
];

export function LightStrip({tone}) {
  return (
    <svg aria-hidden="true" viewBox="0 0 1000 120" preserveAspectRatio="xMidYMid slice">
      {Array.from({length: 16}, (_, i) => (
        <rect
          key={i}
          x={(i % 8) * 131 + (i > 7 ? -48 : 0)}
          y={i > 7 ? 66 : 6}
          width={112}
          height={48}
          rx={24}
          fill={i % 3 ? tone.light : tone.dot}
          opacity={i % 2 ? .55 : .85}
        />
      ))}
    </svg>
  );
}
