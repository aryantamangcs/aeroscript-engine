export type DroneStatus = "running" | "launched" | "terminated";

export interface DroneUnit {
  drone_id: string;
  pid: number;
  status: DroneStatus;
}

export interface AuditLogEntry {
  id: number;
  user_id: number | null;
  email: string | null;
  action: string;
  status: "SUCCESS" | "FAILURE" | "WARNING";
  ip_address: string | null;
  user_agent: string | null;
  details: string | null;
  timestamp: string;
}

export interface GossipMessage {
  id: number;
  drone_id: string;
  x: number;
  y: number;
  status: string;
  received_at: string;
}

export interface FleetStats {
  totalActive: number;
}
