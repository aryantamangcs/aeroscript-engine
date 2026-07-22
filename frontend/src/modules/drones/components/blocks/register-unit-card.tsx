"use client";

import React from "react";
import { PlusCircle } from "lucide-react";
import { Field } from "@/shared/components/custom/form";

interface RegisterUnitCardProps {
  registerInput: string;
  setRegisterInput: (value: string) => void;
  isRegistering: boolean;
  error: string | null;
  handleRegister: (e: React.FormEvent) => void;
}

export const RegisterUnitCard: React.FC<RegisterUnitCardProps> = ({
  registerInput,
  setRegisterInput,
  isRegistering,
  error,
  handleRegister,
}) => {
  return (
    <div className="bg-white dark:bg-slate-900 border border-gray-200 dark:border-slate-800 rounded-2xl p-6 shadow-sm flex flex-col justify-between">
      <div>
        <div className="flex items-center space-x-2 mb-6">
          <PlusCircle className="w-5 h-5 text-blue-600 dark:text-blue-400" />
          <h2 className="text-base font-bold text-gray-900 dark:text-white">
            Register Unit
          </h2>
        </div>

        {error && (
          <div className="mb-4 p-2.5 bg-red-50 dark:bg-red-950/40 border border-red-200 dark:border-red-800 text-xs text-red-600 dark:text-red-400 rounded-lg">
            {error}
          </div>
        )}

        <form onSubmit={handleRegister} className="space-y-4">
          <div>
            <label className="text-[11px] font-bold text-gray-500 dark:text-gray-400 tracking-wider uppercase mb-1.5 block">
              DRONE IDENTIFICATION STRING
            </label>
            <Field.Input
              placeholder="e.g. SKY-772-X"
              value={registerInput}
              onChange={(e) => setRegisterInput(e.target.value)}
              className="bg-gray-50 dark:bg-slate-800"
            />
          </div>

          <button
            type="submit"
            disabled={isRegistering}
            className="w-full py-2.5 px-4 bg-blue-600 hover:bg-blue-700 text-white text-sm font-semibold rounded-xl shadow-sm hover:shadow transition-all duration-200 disabled:opacity-50"
          >
            {isRegistering ? "Adding Unit..." : "Add Drone"}
          </button>
        </form>
      </div>

      <div className="mt-6 pt-4 border-t border-gray-100 dark:border-slate-800 flex items-center justify-center">
        <div className="w-full h-36 bg-gray-100 dark:bg-slate-800/60 rounded-xl border border-gray-200 dark:border-slate-700/60 flex flex-col items-center justify-center overflow-hidden p-3 relative group">
          <svg
            className="w-24 h-24 text-gray-400 dark:text-gray-500 group-hover:scale-105 transition-transform duration-300"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.2"
            strokeLinecap="round"
            strokeLinejoin="round"
          >
            <circle cx="12" cy="12" r="3" />
            <line x1="12" y1="4" x2="12" y2="9" />
            <line x1="12" y1="15" x2="12" y2="20" />
            <line x1="4" y1="12" x2="9" y2="12" />
            <line x1="15" y1="12" x2="20" y2="12" />
            <circle cx="4" cy="4" r="2.5" />
            <circle cx="20" cy="4" r="2.5" />
            <circle cx="4" cy="20" r="2.5" />
            <circle cx="20" cy="20" r="2.5" />
            <line x1="4" y1="4" x2="9" y2="9" />
            <line x1="20" y1="4" x2="15" y2="9" />
            <line x1="4" y1="20" x2="9" y2="15" />
            <line x1="20" y1="20" x2="15" y2="15" />
          </svg>
          <span className="text-[10px] text-gray-400 dark:text-gray-500 font-mono mt-1">
            HARDWARE TELEMETRY READY
          </span>
        </div>
      </div>
    </div>
  );
};
