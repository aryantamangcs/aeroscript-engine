"use client";

import React from "react";
import { RegisterCard } from "../blocks";
import { AuthSecurityBadges } from "../primitives";

export const RegisterSection: React.FC = () => {
  return (
    <div className="flex flex-col items-center justify-center space-y-6 w-full my-auto py-12">
      <RegisterCard />
      <AuthSecurityBadges />
    </div>
  );
};
