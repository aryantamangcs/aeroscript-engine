"use client";

import React from "react";
import Link from "next/link";
import { Field } from "@/shared/components/custom/form";
import { useRegisterForm } from "../../hooks/use-register-form";

export const RegisterCard: React.FC = () => {
  const { formData, error, isLoading, handleChange, handleSubmit } = useRegisterForm();

  return (
    <div className="w-full max-w-md bg-white dark:bg-slate-900 border border-gray-200 dark:border-slate-800 rounded-2xl p-8 shadow-sm">
      <div className="text-center mb-6">
        <h1 className="text-2xl font-bold text-gray-900 dark:text-white tracking-tight">
          Create an Account
        </h1>
        <p className="text-xs text-gray-500 dark:text-gray-400 mt-1">
          Register to access the Distributed Coordination Platform System.
        </p>
      </div>

      {error && (
        <div className="mb-4 p-3 bg-red-50 dark:bg-red-950/40 border border-red-200 dark:border-red-800 text-xs text-red-600 dark:text-red-400 rounded-lg">
          {error}
        </div>
      )}

      <form onSubmit={handleSubmit} className="space-y-4">
        <Field.Input
          label="Full Name"
          type="text"
          placeholder="John Doe"
          value={formData.full_name}
          onChange={(e) => handleChange("full_name", e.target.value)}
          required
        />

        <Field.Input
          label="Email"
          type="email"
          placeholder="name@company.com"
          value={formData.email}
          onChange={(e) => handleChange("email", e.target.value)}
          required
        />

        <Field.PasswordInput
          label="Password"
          placeholder="••••••••"
          value={formData.password}
          onChange={(e) => handleChange("password", e.target.value)}
          required
        />

        <button
          type="submit"
          disabled={isLoading}
          className="w-full py-3 px-4 bg-blue-600 hover:bg-blue-700 text-white text-sm font-semibold rounded-xl shadow-md hover:shadow-lg transition-all duration-200 disabled:opacity-50 mt-2"
        >
          {isLoading ? "Creating Account..." : "Register"}
        </button>

        <div className="text-center pt-2 text-xs text-gray-500">
          Already have an account?{" "}
          <Link href="/login" className="text-blue-600 font-semibold hover:underline">
            Log In
          </Link>
        </div>
      </form>
    </div>
  );
};
