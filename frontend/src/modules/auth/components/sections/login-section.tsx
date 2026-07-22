"use client";

import React from "react";
import { LoginCard } from "../blocks";
import { AuthSecurityBadges } from "../primitives";

export const LoginSection: React.FC = () => {
  return (
    <div className="flex flex-col items-center justify-center space-y-6 w-full my-auto py-12">
      <LoginCard />
      <AuthSecurityBadges />
    </div>
  );
};
