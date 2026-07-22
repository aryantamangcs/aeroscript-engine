"use client";

import React from "react";
import { DroneStatus } from "../../types";

interface StatusBadgeProps {
  status: DroneStatus;
}

const STATUS_CONFIG: Record<DroneStatus, { color: string; label: string }> = {
  running: { color: "bg-emerald-500", label: "Running" },
  launched: { color: "bg-blue-500", label: "Launched" },
  terminated: { color: "bg-red-500", label: "Terminated" },
};

export const StatusBadge: React.FC<StatusBadgeProps> = ({ status }) => {
  const config = STATUS_CONFIG[status] ?? { color: "bg-gray-400", label: status };

  return (
    <div className="flex items-center space-x-2">
      <span className={`w-2 h-2 rounded-full ${config.color}`} />
      <span className="text-xs font-semibold text-gray-700 dark:text-gray-300">
        {config.label}
      </span>
    </div>
  );
};
