"use client";

import { ROLE } from "@/lib";
import { useCallback, useEffect, useState } from "react";
import { useTranslations } from "next-intl";
import { useRouter } from "@/i18n/navigation";
import { useAuth } from "@/context/AuthContext";
import LoginRequired from "@/components/common/LoginRequired/LoginRequired";
import { WorkerDashboardProps } from "@/types";
import { LayoutDashboard } from "lucide-react";
import { DashboardLayout } from "@/components/common/Dashboard/DashboardLayout";

// Import Worker sections
import { WorkerOverview } from "@/components/dashboard/worker/WorkerOverview";
import { apiClient, type Page } from "@/lib/api-client";
import type { JobDto, MeDto } from "@/lib/api-schema";
import { FARM_ROLE } from '@/lib/constants/farm-role';
import { JOB_STATUS } from '@/lib/constants/job-status';
import { EnumUtil } from '@/lib/enum/base-enum';

/**
 * [ORCHESTRATOR]
 */
export default function WorkerDashboardPage() {
  const { user, loading: authLoading } = useAuth();
  const router = useRouter();
  const t = useTranslations("Dashboard");
  const [stats, setStats] = useState<WorkerDashboardProps["stats"] | null>(
    null,
  );
  const [loading, setLoading] = useState(true);
  const [selectedSection, setSelectedSection] = useState("overview");
  const [unauthorized, setUnauthorized] = useState(false);

  // Role-based access control
  useEffect(() => {
    if (!authLoading && user) {
      if (user.role !== ROLE.WORKER.code) {
        setUnauthorized(true);
        // Redirect to appropriate dashboard after short delay
        setTimeout(() => {
          router.push("/dashboard");
        }, 1500);
      }
    }
  }, [user, authLoading, router]);

  const fetchStats = useCallback(async () => {
    setLoading(true);
    try {
      const me = await apiClient.get<MeDto>("/me");
      const farm = me.farms[0];
      if (!farm) throw new Error("no farm");
      // Job outcomes on the worker's farm: completed jobs, and the completed share of finished ones.
      const total = async (status: number) =>
        (await apiClient.get<Page<JobDto>>(`/jobs?farm_id=${farm.farm_id}&status=${status}&limit=1`)).total;
      const [completed, failed, dead] = await Promise.all([
        total(JOB_STATUS.COMPLETED.code),
        total(JOB_STATUS.FAILED.code),
        total(JOB_STATUS.DEAD.code),
      ]);
      const finished = completed + failed + dead;
      setStats({
        assignedFarm: farm.farm_name,
        role: EnumUtil.getByCode(FARM_ROLE, farm.role)?.value ?? "",
        tasksCompleted: completed,
        productivityIndex: finished ? Math.round((completed / finished) * 100) : 0,
        joinDate: Date.now(),
      } as WorkerDashboardProps["stats"]);
    } catch (err) {
      console.error("Worker stats error:", err);
      setStats({
        assignedFarm: t("notAssigned"),
        role: String(user?.role || "Worker"),
        tasksCompleted: 0,
        productivityIndex: 0,
        joinDate: Date.now(),
      });
    } finally {
      setLoading(false);
    }
  }, [user?.role, t]);

  useEffect(() => {
    if (user && !unauthorized) {
      void fetchStats();
    }
  }, [fetchStats, user, unauthorized]);

  if (authLoading) return null;
  if (!user) return <LoginRequired />;

  if (unauthorized) {
    return (
      <div className="h-screen flex flex-col items-center justify-center gap-4">
        <div className="h-12 w-12 bg-red-200 rounded-2xl" />
        <p className="text-red-600 font-black text-sm uppercase tracking-widest">
          Unauthorized Access
        </p>
        <p className="text-muted-foreground text-xs">
          Redirecting to your dashboard...
        </p>
      </div>
    );
  }

  /**
   * Section Definitions
   */
  const sections = [
    {
      id: "overview",
      label: t("overview"),
      icon: LayoutDashboard,
      content: <WorkerOverview stats={stats!} />,
    },
  ];

  if (loading || !stats) {
    return (
      <div className="h-screen flex flex-col items-center justify-center gap-4 animate-pulse text-sky-700">
        <div className="h-12 w-12 bg-sky-500 rounded-2xl" />
        <p className="font-black text-xs uppercase tracking-widest">
          Syncing Mission Data...
        </p>
      </div>
    );
  }

  return (
    <DashboardLayout
      sections={sections}
      selectedSection={selectedSection}
      setSelectedSection={setSelectedSection}
      title={t("workerTitle")}
    />
  );
}
