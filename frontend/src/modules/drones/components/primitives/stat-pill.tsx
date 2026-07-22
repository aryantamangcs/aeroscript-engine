"use client";

import React from "react";

interface StatPillProps {
  count: number;
}

export const StatPill: React.FC<StatPillProps> = ({ count }) => {
  return (
    <span className="px-3 py-1 bg-gray-100 dark:bg-slate-800 text-gray-600 dark:text-gray-400 text-xs font-semibold rounded-full border border-gray-200 dark:border-slate-700">
      {count} Units Active
    </span>
  );
};
