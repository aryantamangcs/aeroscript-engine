"use client";

import React from "react";
import { History } from "lucide-react";
import { useAuditLogs } from "../../hooks/use-audit-logs";

const STATUS_DOT: Record<string, string> = {
  SUCCESS: "bg-emerald-500",
  FAILURE: "bg-red-500",
  WARNING: "bg-amber-500",
};

export const AuditLogTable: React.FC = () => {
  const { logs, isLoading } = useAuditLogs();

  return (
    <div className="bg-white dark:bg-slate-900 border border-gray-200 dark:border-slate-800 rounded-2xl p-6 shadow-sm">
      <div className="flex items-center justify-between mb-6">
        <div className="flex items-center space-x-2">
          <History className="w-5 h-5 text-blue-600 dark:text-blue-400" />
          <h2 className="text-base font-bold text-gray-900 dark:text-white">
            Audit Log
          </h2>
        </div>
        <span className="text-[10px] font-bold text-gray-400 dark:text-gray-500 uppercase tracking-widest">
          SYSTEM AUDIT TRAIL
        </span>
      </div>

      <div className="overflow-x-auto">
        <table className="w-full text-left border-collapse">
          <thead>
            <tr className="border-b border-gray-200 dark:border-slate-800 text-[11px] font-bold text-gray-400 dark:text-gray-500 uppercase tracking-wider">
              <th className="py-3 px-3">TIMESTAMP</th>
              <th className="py-3 px-3">USER</th>
              <th className="py-3 px-3">ACTION</th>
              <th className="py-3 px-3">DETAILS</th>
              <th className="py-3 px-3 text-right">STATUS</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-gray-100 dark:divide-slate-800/60 text-xs">
            {isLoading ? (
              <tr>
                <td colSpan={5} className="py-8 text-center text-gray-400">
                  Loading audit logs...
                </td>
              </tr>
            ) : logs.length === 0 ? (
              <tr>
                <td colSpan={5} className="py-8 text-center text-gray-400">
                  No audit log entries recorded.
                </td>
              </tr>
            ) : (
              logs.map((log) => (
                <tr key={log.id} className="hover:bg-gray-50/60 dark:hover:bg-slate-800/40 transition-colors">
                  <td className="py-4 px-3 text-gray-500 dark:text-gray-400">
                    {new Date(log.timestamp).toLocaleString()}
                  </td>
                  <td className="py-4 px-3 font-bold text-gray-900 dark:text-white">
                    {log.email || `User #${log.user_id}`}
                  </td>
                  <td className="py-4 px-3 text-gray-700 dark:text-gray-300 font-medium">
                    {log.action}
                  </td>
                  <td className="py-4 px-3 text-gray-500 dark:text-gray-400 max-w-xs truncate">
                    {log.details || "—"}
                  </td>
                  <td className="py-4 px-3 text-right">
                    <span
                      className={`inline-block w-2 h-2 rounded-full ${STATUS_DOT[log.status] ?? "bg-gray-400"}`}
                      title={log.status}
                    />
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
