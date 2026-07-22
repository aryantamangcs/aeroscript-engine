"use client";

import { useState, useEffect, useCallback } from "react";
import { fetchActiveDrones, launchDroneApi, destroyDroneApi } from "../api";
import { DroneUnit } from "../types";

export function useDrones() {
  const [drones, setDrones] = useState<DroneUnit[]>([]);
  const [isLoading, setIsLoading] = useState<boolean>(true);
  const [registerInput, setRegisterInput] = useState<string>("");
  const [isRegistering, setIsRegistering] = useState<boolean>(false);
  const [error, setError] = useState<string | null>(null);

  const loadDrones = useCallback(async () => {
    try {
      const data = await fetchActiveDrones();
      setDrones(data);
    } catch {
      setDrones([]);
    } finally {
      setIsLoading(false);
    }
  }, []);

  useEffect(() => {
    loadDrones();
  }, [loadDrones]);

  const handleRegister = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!registerInput.trim()) {
      setError("Please enter a valid Drone Identification String.");
      return;
    }

    setIsRegistering(true);
    setError(null);

    try {
      const newDrone = await launchDroneApi(registerInput.trim());
      setDrones((prev) => [newDrone, ...prev]);
      setRegisterInput("");
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : "Failed to register drone.");
    } finally {
      setIsRegistering(false);
    }
  };

  const handleDestroy = async (droneId: string) => {
    try {
      await destroyDroneApi(droneId);
      setDrones((prev) => prev.filter((d) => d.drone_id !== droneId));
    } catch (err: unknown) {
      console.error("Failed to destroy drone:", err);
    }
  };

  return {
    drones,
    isLoading,
    registerInput,
    setRegisterInput,
    isRegistering,
    error,
    handleRegister,
    handleDestroy,
  };
}
