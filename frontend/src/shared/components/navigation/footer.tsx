"use client";

import React from "react";
import Link from "next/link";
import { APP_NAME } from "@/core/config/constants";

export const Footer: React.FC = () => {
  const currentYear = new Date().getFullYear();

  return (
    <footer className="w-full bg-white dark:bg-slate-900 border-t border-gray-200 dark:border-slate-800 py-4 px-6 text-xs text-gray-500 dark:text-gray-400">
      <div className="max-w-7xl mx-auto flex flex-col sm:flex-row items-center justify-between gap-3">
        <div>
          © {currentYear} {APP_NAME}. All rights reserved.
        </div>
        <div className="flex items-center space-x-6">
          <Link href="#" className="hover:text-gray-800 dark:hover:text-gray-200 transition-colors">
            Terms
          </Link>
          <Link href="#" className="hover:text-gray-800 dark:hover:text-gray-200 transition-colors">
            Privacy
          </Link>
          <Link href="#" className="hover:text-gray-800 dark:hover:text-gray-200 transition-colors">
            Help
          </Link>
          <Link href="#" className="hover:text-gray-800 dark:hover:text-gray-200 transition-colors">
            Contact
          </Link>
        </div>
      </div>
    </footer>
  );
};
