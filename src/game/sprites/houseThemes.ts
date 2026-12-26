// ============================================================================
// 3.33: how the house of each realm looks. Outside, the house decor
// (`house_a` / `house_b`) is repainted with the realm's colors (`d_house_a@ink`
// and so on); inside, the window shows the realm's sky and land and the dark
// around the room takes the realm's tone. Root Village (R-1) keeps the
// original look. A new realm without an entry here gets the R-1 look.
// ============================================================================

export interface HouseTheme {
  /** Outside: walls, roof and door */
  wall: string;
  roof: string;
  door: string;
  /** Snow on the roof */
  snow?: boolean;
  /** Inside: the sky and the land seen through the window */
  sky: string;
  land: string;
  /** Inside: the dark around the room */
  backdrop: string;
}

export const HOUSE_THEMES: Record<string, HouseTheme> = {
  ink: { wall: '#e8e4f0', roof: '#2b2d5c', door: '#3a2a4a', sky: '#c9b8ff', land: '#3b3470', backdrop: '#120f1e' },
  magnet: { wall: '#d8dde6', roof: '#b83a3a', door: '#3a3f4a', sky: '#2a6cb0', land: '#0f2a4a', backdrop: '#0b1220' },
  storm: { wall: '#c9ccd6', roof: '#4b5563', door: '#3f3f46', sky: '#6b7a99', land: '#4a5568', backdrop: '#121620' },
  clock: { wall: '#f1e3c0', roof: '#b7791f', door: '#6b4423', sky: '#f6d38b', land: '#a3742c', backdrop: '#1c140a' },
  music: { wall: '#efe6ff', roof: '#7c3aed', door: '#3b2a5a', sky: '#3b1a80', land: '#a78bfa', backdrop: '#140c24' },
  ice: { wall: '#e0f2fe', roof: '#5b8fc7', door: '#4a6a8a', snow: true, sky: '#7ee8c7', land: '#f0f9ff', backdrop: '#0c1a26' },
  volcano: { wall: '#d6c2a8', roof: '#7f1d1d', door: '#3a2418', sky: '#f97316', land: '#3f2a20', backdrop: '#1c0d08' },
  mirror: { wall: '#f5f3ff', roof: '#8b9cf0', door: '#6d5ba8', sky: '#e0e7ff', land: '#c7d2fe', backdrop: '#14142a' },
  bubble: { wall: '#e0fbff', roof: '#22b8cf', door: '#1e6f7a', sky: '#a5f3fc', land: '#38bdf8', backdrop: '#08202a' },
  lantern: { wall: '#f3e2c2', roof: '#2f5d3a', door: '#5a3a22', sky: '#1f2a44', land: '#1c3d2a', backdrop: '#0e140e' },
  garden: { wall: '#fdf2e9', roof: '#e86a92', door: '#7a4a2a', sky: '#bfe6ff', land: '#7ccf6a', backdrop: '#12180c' },
  observatory: { wall: '#dbe4ff', roof: '#312e81', door: '#2a2a55', sky: '#0b1033', land: '#4c4f8a', backdrop: '#090b1f' },
  workshop: { wall: '#fffdf7', roof: '#e0b04a', door: '#9a6a3a', sky: '#cfe8ff', land: '#e8dcc0', backdrop: '#1a160e' },
  dunes: { wall: '#f3d9a4', roof: '#c2703d', door: '#7a4a2a', sky: '#fbd38d', land: '#e8b86a', backdrop: '#1f160a' },
  dreams: { wall: '#ede9fe', roof: '#6d5bd0', door: '#4a3a8a', sky: '#312e81', land: '#a78bfa', backdrop: '#120f26' },
  fireworks: { wall: '#fde7ef', roof: '#be185d', door: '#5a2a3a', sky: '#1e1b4b', land: '#3b2a5a', backdrop: '#140a1a' },
  railway: { wall: '#d9c4a5', roof: '#4b5d3a', door: '#4a3020', sky: '#9cc7e8', land: '#6b7a5a', backdrop: '#16120c' },
  tides: { wall: '#f1f5f9', roof: '#1e40af', door: '#5a3a22', sky: '#1e3a6e', land: '#1e5f8a', backdrop: '#0a1420' },
  seasons: { wall: '#f4e4c8', roof: '#c2410c', door: '#6b3a1a', sky: '#bfe3ff', land: '#e0a040', backdrop: '#18120a' },
  globe: { wall: '#fff1f2', roof: '#b91c1c', door: '#7a3a1a', snow: true, sky: '#dbeafe', land: '#ffffff', backdrop: '#101828' },
  bamboo: { wall: '#eef2df', roof: '#3f6212', door: '#5a3a1a', sky: '#d1e7dd', land: '#6b8f5a', backdrop: '#0f1a12' },
  manor: { wall: '#9ca3af', roof: '#3b2a4a', door: '#2a1a2a', sky: '#2a2340', land: '#3a3a4a', backdrop: '#0c0a12' },
  temple: { wall: '#ecd9a8', roof: '#b45309', door: '#6b4423', sky: '#fcd38a', land: '#e0b060', backdrop: '#1c1408' },
  reverie: { wall: '#fdf2f8', roof: '#f472b6', door: '#a78bfa', sky: '#fbcfe8', land: '#bbf7d0', backdrop: '#1e1428' },
  halls: { wall: '#e8d98a', roof: '#a3a08a', door: '#8b6b3e', sky: '#d6c56a', land: '#b5a77a', backdrop: '#17150c' },
  cartridge: { wall: '#c4b5fd', roof: '#d946ef', door: '#1e1b4b', sky: '#3b0764', land: '#22d3ee', backdrop: '#0a0612' },
  plaza: { wall: '#fbcfe8', roof: '#2dd4bf', door: '#7c3aed', sky: '#f9a8d4', land: '#e2e8f0', backdrop: '#1e1b4b' },
  flipper: { wall: '#1e1b4b', roof: '#22d3ee', door: '#f472b6', sky: '#0f172a', land: '#7c3aed', backdrop: '#05030f' },
  savanna: { wall: '#fef3c7', roof: '#a16207', door: '#7c4a26', sky: '#f59e0b', land: '#eab308', backdrop: '#2a160c' },
  foundry: { wall: '#e7e5e4', roof: '#7c3a14', door: '#d4a017', sky: '#3a2316', land: '#6b7280', backdrop: '#140c0a' },
  theater: { wall: '#fecdd3', roof: '#9f1239', door: '#d4a017', sky: '#3b0d1f', land: '#a0693a', backdrop: '#12060c' },
  highlands: { wall: '#fef3c7', roof: '#b45309', door: '#15803d', sky: '#7dd3fc', land: '#65a30d', backdrop: '#1c1917' },
  apiary: { wall: '#fef3c7', roof: '#d97706', door: '#92400e', sky: '#fde68a', land: '#f59e0b', backdrop: '#291a08' },
  caldera: { wall: '#e0f2fe', roof: '#fb7185', door: '#0e7490', sky: '#67e8f9', land: '#06b6d4', backdrop: '#082032' },
  citadel: { wall: '#e2e8f0', roof: '#9f1239', door: '#4f46e5', sky: '#4c1d95', land: '#64748b', backdrop: '#120b24' },
  alchemy: { wall: '#d6d3d1', roof: '#059669', door: '#7c3aed', sky: '#1e1b4b', land: '#34d399', backdrop: '#0b141a' },
  yarn: { wall: '#fff1dc', roof: '#e5484d', door: '#2bb3a3', sky: '#a9dcf5', land: '#6cc070', backdrop: '#24122a' },
  post: { wall: '#fdf3df', roof: '#34508c', door: '#d6404a', sky: '#f2b48a', land: '#b1503f', backdrop: '#1a1220' },
  fossil: { wall: '#f1e7cf', roof: '#4fae5a', door: '#9a5bc4', sky: '#f9d49a', land: '#dc9a5c', backdrop: '#24161e' },
  fair: { wall: '#fff7ed', roof: '#ef4444', door: '#2563eb', sky: '#7e22ce', land: '#c08457', backdrop: '#1e1b5c' },
};

/** The backdrop around the room of R-1 (and of a realm without a theme) */
export const HOME_BACKDROP = '#1a120c';
