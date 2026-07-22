"use client";

import React from "react";
import Link from "next/link";
import { APP_NAME } from "@/core/config/constants";
import { Footer } from "@/shared/components/navigation";
import { LoginSection } from "../components/sections";

export const LoginView: React.FC = () => {
  return (
    <div className="min-h-screen flex flex-col bg-gray-50 dark:bg-slate-950 font-sans">
      {/* Header matching aero-login.png */}
      <header className="w-full bg-white dark:bg-slate-900 border-b border-gray-200 dark:border-slate-800 py-4 px-8">
        <div className="max-w-7xl mx-auto">
          <Link href="/login" className="text-xl font-bold text-blue-700 dark:text-blue-500 tracking-tight">
            {APP_NAME}
          </Link>
        </div>
      </header>

      {/* Main Content */}
      <main className="flex-1 flex items-center justify-center p-6">
        <LoginSection />
      </main>

      {/* Footer matching aero-login.png */}
      <Footer />
    </div>
  );
};
