"use client";

import React from "react";
import Link from "next/link";
import { Field } from "@/shared/components/custom/form";
import { useLoginForm } from "../../hooks/use-login-form";

export const LoginCard: React.FC = () => {
  const { formData, error, isLoading, handleChange, handleSubmit } = useLoginForm();

  return (
    <div className="w-full max-w-md bg-white dark:bg-slate-900 border border-gray-200 dark:border-slate-800 rounded-2xl p-8 shadow-sm">
      <div className="text-center mb-6">
        <h1 className="text-2xl font-bold text-gray-900 dark:text-white tracking-tight">
          Welcome back
        </h1>
        <p className="text-xs text-gray-500 dark:text-gray-400 mt-1">
          Please enter your details to sign in.
        </p>
      </div>

      {error && (
        <div className="mb-4 p-3 bg-red-50 dark:bg-red-950/40 border border-red-200 dark:border-red-800 text-xs text-red-600 dark:text-red-400 rounded-lg">
          {error}
        </div>
      )}

      <form onSubmit={handleSubmit} className="space-y-4">
        <Field.Input
          label="Email"
          type="email"
          placeholder="name@company.com"
          value={formData.email}
          onChange={(e) => handleChange("email", e.target.value)}
          required
        />

        <div className="space-y-1">
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold text-gray-700 dark:text-gray-300">
              Password
            </span>
            <Link
              href="#"
              className="text-xs font-semibold text-blue-600 dark:text-blue-400 hover:underline"
            >
              Forgot password?
            </Link>
          </div>
          <Field.PasswordInput
            placeholder="••••••••"
            value={formData.password}
            onChange={(e) => handleChange("password", e.target.value)}
            required
          />
        </div>

        <div className="flex items-center justify-start space-x-2 pt-1">
          <input
            id="keep-signed-in"
            type="checkbox"
            checked={formData.keepSignedIn}
            onChange={(e) => handleChange("keepSignedIn", e.target.checked)}
            className="w-4 h-4 text-blue-600 border-gray-300 rounded focus:ring-blue-500 dark:border-slate-700 dark:bg-slate-800"
          />
          <label htmlFor="keep-signed-in" className="text-xs text-gray-600 dark:text-gray-400">
            Keep me signed in
          </label>
        </div>

        <button
          type="submit"
          disabled={isLoading}
          className="w-full py-3 px-4 bg-blue-600 hover:bg-blue-700 text-white text-sm font-semibold rounded-xl shadow-md hover:shadow-lg transition-all duration-200 disabled:opacity-50 mt-2"
        >
          {isLoading ? "Signing in..." : "Log In"}
        </button>

        <div className="text-center pt-2 text-xs text-gray-500">
          Don&apos;t have an account?{" "}
          <Link href="/register" className="text-blue-600 font-semibold hover:underline">
            Sign up
          </Link>
        </div>
      </form>
    </div>
  );
};
