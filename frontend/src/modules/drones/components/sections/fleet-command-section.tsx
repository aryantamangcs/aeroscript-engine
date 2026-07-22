"use client";

import React from "react";
import { useDrones } from "../../hooks/use-drones";
import { RegisterUnitCard, ActiveDronesTable, AuditLogTable, GossipFeedTable } from "../blocks";

export const FleetCommandSection: React.FC = () => {
  const dronesState = useDrones();

  return (
    <div className="space-y-8 w-full max-w-7xl mx-auto py-8 px-6">
      <div className="space-y-2">
        <h1 className="text-3xl font-extrabold text-gray-900 dark:text-white tracking-tight">
          Fleet Command
        </h1>
        <p className="text-sm text-gray-600 dark:text-gray-400 max-w-3xl leading-relaxed">
          Manage your autonomous drone network with high-precision control. Add new units or decommission active hardware instantly.
        </p>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-12 gap-8 items-stretch">
        <div className="lg:col-span-4 flex flex-col">
          <RegisterUnitCard
            registerInput={dronesState.registerInput}
            setRegisterInput={dronesState.setRegisterInput}
            isRegistering={dronesState.isRegistering}
            error={dronesState.error}
            handleRegister={dronesState.handleRegister}
          />
        </div>
        <div className="lg:col-span-8 flex flex-col">
          <ActiveDronesTable
            drones={dronesState.drones}
            isLoading={dronesState.isLoading}
            handleDestroy={dronesState.handleDestroy}
          />
        </div>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
        <div className="w-full">
          <GossipFeedTable />
        </div>
        <div className="w-full">
          <AuditLogTable />
        </div>
      </div>
    </div>
  );
};
