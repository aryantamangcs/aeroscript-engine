"use client";

import React from "react";
import { Lock, ShieldCheck } from "lucide-react";

export const AuthSecurityBadges: React.FC = () => {
  return (
    <div className="flex items-center justify-center space-x-6 text-xs text-gray-600 dark:text-gray-400 font-medium">
      <div className="flex items-center space-x-1.5">
        <Lock className="w-3.5 h-3.5 text-gray-500" />
        <span>Secure Encryption</span>
      </div>
      <div className="flex items-center space-x-1.5">
        <ShieldCheck className="w-3.5 h-3.5 text-gray-500" />
        <span>GDPR Compliant</span>
      </div>
    </div>
  );
};
