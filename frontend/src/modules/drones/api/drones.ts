import { API_ENDPOINTS } from "@/core/config/api";
import { httpClient } from "@/shared/lib";
import { DroneUnit, AuditLogEntry, GossipMessage } from "../types";

interface DroneListResponse {
  drones: DroneUnit[];
}

export async function fetchActiveDrones(): Promise<DroneUnit[]> {
  const data = await httpClient<DroneListResponse>(API_ENDPOINTS.DRONES.LIST);
  return data.drones;
}

export async function launchDroneApi(droneId: string): Promise<DroneUnit> {
  return await httpClient<DroneUnit>(API_ENDPOINTS.DRONES.LAUNCH, {
    method: "POST",
    body: JSON.stringify({ drone_id: droneId }),
  });
}

export async function destroyDroneApi(droneId: string): Promise<void> {
  await httpClient(API_ENDPOINTS.DRONES.DESTROY(droneId), { method: "DELETE" });
}

export async function fetchAuditLogs(): Promise<AuditLogEntry[]> {
  return await httpClient<AuditLogEntry[]>(API_ENDPOINTS.AUDIT.LOGS);
}

export async function fetchGossipFeed(): Promise<GossipMessage[]> {
  return await httpClient<GossipMessage[]>(API_ENDPOINTS.DRONES.GOSSIP);
}
