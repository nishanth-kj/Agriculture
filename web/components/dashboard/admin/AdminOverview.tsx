"use client";

import React from "react";
import { useFormatter, useTranslations } from "next-intl";
import { Activity, Globe, ShieldCheck, TrendingUp, Users as UsersIcon } from "lucide-react";
import { FaChartBar, FaGlobe, FaUserSecret } from "react-icons/fa";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { AdminDashboardProps, RoleStat, ROLE } from "@/types";

export default function Overview({ stats }: { stats: AdminDashboardProps["stats"] }) {
  const t = useTranslations("AdminOverview");
  const format = useFormatter();
  if (!stats) return null;

  const cards = [
    { label: t("users"), val: format.number(stats.totalUsers), icon: UsersIcon },
    {
      label: t("inventoryValue"),
      val: format.number(stats.totalValuation, { style: "currency", currency: "INR", maximumFractionDigits: 0 }),
      icon: TrendingUp,
    },
    { label: t("apiStatus"), val: stats.systemStatus, icon: ShieldCheck },
    { label: t("roles"), val: format.number(stats.roleDistribution.length), icon: Activity },
  ];

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-3xl font-bold tracking-tight">{t("title")}</h1>
        <p className="text-muted-foreground mt-1">{t("subtitle")}</p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        {cards.map((stat) => (
          <Card key={stat.label}>
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium">{stat.label}</CardTitle>
              <stat.icon className="h-4 w-4 text-muted-foreground" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold">{stat.val}</div>
            </CardContent>
          </Card>
        ))}
      </div>

      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <Globe className="h-5 w-5" />
            {t("rolesTitle")}
          </CardTitle>
          <CardDescription>{t("rolesDescription")}</CardDescription>
        </CardHeader>
        <CardContent>
          <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
            {stats.roleDistribution.map((role: RoleStat) => (
              <div key={role.name} className="flex flex-col items-center p-4 rounded-lg border bg-muted/30 hover:bg-accent transition-colors text-center group">
                <div className="p-3 bg-background rounded-md mb-3 group-hover:bg-primary group-hover:text-primary-foreground transition-colors">
                  {role.name === ROLE.ADMIN.value && <FaUserSecret size={20} />}
                  {role.name === ROLE.FARMER.value && <FaGlobe size={20} />}
                  {role.name === ROLE.WORKER.value && <FaChartBar size={20} />}
                </div>
                <p className="text-xs font-bold text-muted-foreground uppercase tracking-wider mb-1">{role.name}</p>
                <p className="text-3xl font-bold">{format.number(role.count)}</p>
              </div>
            ))}
            {stats.roleDistribution.length === 0 && (
              <div className="col-span-3 py-10 flex items-center justify-center text-sm text-muted-foreground border-2 border-dashed rounded-lg">
                {t("noRoles")}
              </div>
            )}
          </div>
        </CardContent>
      </Card>
    </div>
  );
}
