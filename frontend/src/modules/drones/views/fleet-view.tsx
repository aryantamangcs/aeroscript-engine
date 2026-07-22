"use client";

import React from "react";
import { Navbar, Footer } from "@/shared/components/navigation";
import { FleetCommandSection } from "../components/sections";

export const FleetView: React.FC = () => {
  return (
    <div className="min-h-screen flex flex-col bg-gray-50 dark:bg-slate-950 font-sans">
      <Navbar />
      <main className="flex-1">
        <FleetCommandSection />
      </main>
      <Footer />
    </div>
  );
};
