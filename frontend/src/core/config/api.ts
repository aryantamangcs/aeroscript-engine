export const API_BASE_URL = process.env.NEXT_PUBLIC_API_URL || "http://localhost:8000";

export const API_ENDPOINTS = {
  AUTH: {
    LOGIN: "/api/v1/auth/login",
    REGISTER: "/api/v1/auth/register",
    ME: "/api/v1/users/me",
  },
  DRONES: {
    LIST: "/api/v1/drones",
    LAUNCH: "/api/v1/drones/launch",
    DESTROY: (droneId: string) => `/api/v1/drones/${droneId}`,
    GOSSIP: "/api/v1/drones/gossip",
  },
  AUDIT: {
    LOGS: "/api/v1/audit-logs",
  },
} as const;
