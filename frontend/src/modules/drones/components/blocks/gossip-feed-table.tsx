"use client";

import React from "react";
import { Radio } from "lucide-react";
import { useGossipFeed } from "../../hooks";

const STATUS_BADGE: Record<string, string> = {
  SEARCHING: "bg-teal-100 text-teal-700 dark:bg-teal-900/40 dark:text-teal-300",
  COVERED: "bg-green-100 text-green-700 dark:bg-green-900/40 dark:text-green-300",
  HOVER: "bg-amber-100 text-amber-700 dark:bg-amber-900/40 dark:text-amber-300",
  RTL: "bg-sky-100 text-sky-700 dark:bg-sky-900/40 dark:text-sky-300",
  LANDED: "bg-gray-100 text-gray-500 dark:bg-gray-800 dark:text-gray-400",
  IDLE: "bg-gray-100 text-gray-500 dark:bg-gray-800 dark:text-gray-400",
};

export const GossipFeedTable: React.FC = () => {
  const { messages, isLoading } = useGossipFeed();

  return (
    <div className="bg-white dark:bg-slate-900 border border-gray-200 dark:border-slate-800 rounded-2xl p-6 shadow-sm">
      <div className="flex items-center justify-between mb-6">
        <div className="flex items-center space-x-2">
          <Radio className="w-5 h-5 text-emerald-600 dark:text-emerald-400" />
          <h2 className="text-base font-bold text-gray-900 dark:text-white">
            Gossip Feed
          </h2>
        </div>
        <span className="text-[10px] font-bold text-gray-400 dark:text-gray-500 uppercase tracking-widest">
          DRONE PEER TELEMETRY
        </span>
      </div>

      <div className="overflow-x-auto">
        <table className="w-full text-left border-collapse">
          <thead>
            <tr className="border-b border-gray-200 dark:border-slate-800 text-[11px] font-bold text-gray-400 dark:text-gray-500 uppercase tracking-wider">
              <th className="py-3 px-3">RECEIVED</th>
              <th className="py-3 px-3">DRONE</th>
              <th className="py-3 px-3">POSITION</th>
              <th className="py-3 px-3 text-right">STATUS</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-gray-100 dark:divide-slate-800/60 text-xs">
            {isLoading ? (
              <tr>
                <td colSpan={4} className="py-8 text-center text-gray-400">
                  Listening for gossip...
                </td>
              </tr>
            ) : messages.length === 0 ? (
              <tr>
                <td colSpan={4} className="py-8 text-center text-gray-400">
                  No gossip messages received yet. Launch a drone to see heartbeats.
                </td>
              </tr>
            ) : (
              messages.map((msg) => (
                <tr
                  key={msg.id}
                  className="hover:bg-gray-50/60 dark:hover:bg-slate-800/40 transition-colors"
                >
                  <td className="py-4 px-3 text-gray-500 dark:text-gray-400">
                    {new Date(msg.received_at).toLocaleTimeString()}
                  </td>
                  <td className="py-4 px-3 font-bold text-gray-900 dark:text-white font-mono text-[11px]">
                    {msg.drone_id}
                  </td>
                  <td className="py-4 px-3 text-gray-700 dark:text-gray-300 font-mono text-[11px]">
                    ({msg.x.toFixed(1)}, {msg.y.toFixed(1)})
                  </td>
                  <td className="py-4 px-3 text-right">
                    <span
                      className={`inline-block px-2 py-0.5 rounded-full text-[10px] font-bold ${
                        STATUS_BADGE[msg.status] ?? "bg-gray-100 text-gray-500"
                      }`}
                    >
                      {msg.status}
                    </span>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
};
