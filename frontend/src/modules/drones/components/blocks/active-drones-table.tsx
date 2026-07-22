"use client";

import React from "react";
import { Radio } from "lucide-react";
import { StatusBadge, StatPill } from "../primitives";
import { DroneUnit } from "../../types";

interface ActiveDronesTableProps {
  drones: DroneUnit[];
  isLoading: boolean;
  handleDestroy: (droneId: string) => void;
}

export const ActiveDronesTable: React.FC<ActiveDronesTableProps> = ({
  drones,
  isLoading,
  handleDestroy,
}) => {
  return (
    <div className="bg-white dark:bg-slate-900 border border-gray-200 dark:border-slate-800 rounded-2xl p-6 shadow-sm flex flex-col justify-between">
      <div>
        <div className="flex items-center justify-between mb-6">
          <div className="flex items-center space-x-2">
            <Radio className="w-5 h-5 text-blue-600 dark:text-blue-400" />
            <h2 className="text-base font-bold text-gray-900 dark:text-white">
              Active Drones
            </h2>
          </div>
          <StatPill count={drones.length} />
        </div>

        <div className="overflow-x-auto">
          <table className="w-full text-left border-collapse">
            <thead>
              <tr className="border-b border-gray-200 dark:border-slate-800 text-[11px] font-bold text-gray-400 dark:text-gray-500 uppercase tracking-wider">
                <th className="py-3 px-3">STATUS</th>
                <th className="py-3 px-3">DRONE ID</th>
                <th className="py-3 px-3">PID</th>
                <th className="py-3 px-3 text-right">ACTIONS</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-gray-100 dark:divide-slate-800/60 text-xs">
              {isLoading ? (
                <tr>
                  <td colSpan={4} className="py-8 text-center text-gray-400">
                    Loading active fleet telemetry...
                  </td>
                </tr>
              ) : drones.length === 0 ? (
                <tr>
                  <td colSpan={4} className="py-8 text-center text-gray-400">
                    No active drones in network. Register a unit to begin.
                  </td>
                </tr>
              ) : (
                drones.map((drone) => (
                  <tr key={drone.drone_id} className="hover:bg-gray-50/60 dark:hover:bg-slate-800/40 transition-colors">
                    <td className="py-4 px-3">
                      <StatusBadge status={drone.status} />
                    </td>
                    <td className="py-4 px-3 font-bold text-gray-900 dark:text-white tracking-tight">
                      {drone.drone_id}
                    </td>
                    <td className="py-4 px-3 text-gray-500 dark:text-gray-400 font-mono">
                      {drone.pid}
                    </td>
                    <td className="py-4 px-3 text-right">
                      <button
                        onClick={() => handleDestroy(drone.drone_id)}
                        className="px-3.5 py-1.5 bg-red-700 hover:bg-red-800 text-white text-[11px] font-bold rounded-lg transition-colors tracking-wide uppercase"
                      >
                        DESTROY
                      </button>
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
};
