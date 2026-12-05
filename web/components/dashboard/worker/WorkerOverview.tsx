"use client";

import React from "react";
import { useFormatter, useTranslations } from "next-intl";
import { Activity } from "lucide-react";
import { FaCheckCircle, FaIdCard } from "react-icons/fa";

import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { WorkerDashboardProps } from "@/types";

export function WorkerOverview({ stats }: WorkerDashboardProps) {
  const t = useTranslations("WorkerOverview");
  const format = useFormatter();
  if (!stats) return null;

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-3xl font-bold tracking-tight">{t("title")}</h1>
        <p className="text-muted-foreground mt-1">{t("subtitle")}</p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        <Card className="lg:col-span-2">
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">{t("role")}</CardTitle>
            <FaIdCard className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent className="space-y-1">
            <div className="text-2xl font-bold uppercase">{stats.role}</div>
            <p className="text-sm text-muted-foreground">
              {t("assignedTo")} <span className="font-semibold text-foreground">{stats.assignedFarm}</span>
            </p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">{t("completionRate")}</CardTitle>
            <Activity className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold">
              {format.number(stats.productivityIndex / 100, { style: "percent" })}
            </div>
            <div className="mt-3 h-2 w-full bg-secondary rounded-full overflow-hidden">
              <div className="h-full bg-primary rounded-full" style={{ width: `${stats.productivityIndex}%` }} />
            </div>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">{t("tasksCompleted")}</CardTitle>
            <FaCheckCircle className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold">{format.number(stats.tasksCompleted)}</div>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
