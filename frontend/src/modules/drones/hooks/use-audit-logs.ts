"use client";

import { useState, useEffect } from "react";
import { fetchAuditLogs } from "../api";
import { AuditLogEntry } from "../types";

export function useAuditLogs() {
  const [logs, setLogs] = useState<AuditLogEntry[]>([]);
  const [isLoading, setIsLoading] = useState<boolean>(true);

  useEffect(() => {
    let mounted = true;
    async function loadLogs() {
      const data = await fetchAuditLogs();
      if (mounted) {
        setLogs(data);
        setIsLoading(false);
      }
    }
    loadLogs();
    return () => {
      mounted = false;
    };
  }, []);

  return {
    logs,
    isLoading,
  };
}
