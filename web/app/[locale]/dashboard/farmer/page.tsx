"use client";

import { ROLE } from "@/lib";
import { useCallback, useEffect, useState } from "react";
import { useTranslations } from "next-intl";
import { useRouter } from "@/i18n/navigation";
import { useAuth } from "@/context/AuthContext";
import LoginRequired from "@/components/common/LoginRequired/LoginRequired";
import { FarmerDashboardProps, WeatherData, MarketPriceEntry } from "@/types";
import dayjs from "dayjs";
import { toast } from "sonner";
import { 
  LayoutDashboard,
  Package, 
  FlaskConical, 
  Sprout, 
  Bug,
  Users,
} from "lucide-react";
import { DashboardLayout } from "@/components/common/Dashboard/DashboardLayout";
import { apiClient } from "@/lib/api-client";
import type { FarmDashboardDto, MeDto } from "@/lib/api-schema";

/** The farm this view works on: the first farm the user owns or manages (from /me). */
async function currentFarmId(): Promise<number> {
  const me = await apiClient.get<MeDto>("/me");
  const farm = me.farms.find((f) => f.role === "farm_owner" || f.role === "farm_manager") ?? me.farms[0];
  if (!farm) throw new Error("You are not a member of any farm yet");
  return farm.farm_id;
}

// Import Farmer sections individually
import {
  FarmerOverview,
  SoilHealthView,
  CropPredictionView,
  PestPredictionView,
  InventoryView,
  WorkersView,
} from "@/components/dashboard/farmer";


/**
 * [ORCHESTRATOR]
 */
export default function FarmerDashboardPage() {
  const { user, loading: authLoading } = useAuth();
  const router = useRouter();
  const t = useTranslations("Dashboard");
  
  // Data State
  const [stats, setStats] = useState<FarmerDashboardProps["stats"] | null>(null);
  const [weather, setWeather] = useState<WeatherData | null>(null);
  const [marketPrices, setMarketPrices] = useState<MarketPriceEntry[]>([]);
  
  // UI State
  const [loading, setLoading] = useState(true);
  const [showAllPrices, setShowAllPrices] = useState(false);
  const [selectedSection, setSelectedSection] = useState("overview");
  const [unauthorized, setUnauthorized] = useState(false);

  // Role-based access control
  useEffect(() => {
    if (!authLoading && user) {
      const userRole = String(user.role).toUpperCase();
      const farmerRole = String(ROLE.FARMER.value).toUpperCase();
      
      if (userRole !== farmerRole) {
        setUnauthorized(true);
        // Redirect to appropriate dashboard after short delay
        setTimeout(() => {
          router.push("/dashboard");
        }, 1500);
      }
    }
  }, [user, authLoading, router]);

  const fetchStats = useCallback(async () => {
    try {
      const farmId = await currentFarmId();
      const d = await apiClient.get<FarmDashboardDto>(`/farms/${farmId}/dashboard`);
      setStats({
        revenue: Number(d.inventory_revenue),
        cost: Number(d.inventory_cost),
        profit: Number(d.inventory_profit),
        inventoryCount: d.inventory_items,
        labourCount: Math.max(d.members - 1, 0),
      } as FarmerDashboardProps["stats"]);
    } catch (err) {
      console.error("Farmer stats error:", err);
      setStats({
        revenue: 0,
        cost: 0,
        profit: 0,
        inventoryCount: 0,
        labourCount: 0,
      });
    }
  }, []);

  const fetchClimate = useCallback(async () => {
    if (navigator.geolocation) {
      navigator.geolocation.getCurrentPosition(async (position) => {
        const lat = position.coords.latitude;
        const lon = position.coords.longitude;
        try {
          const res = await fetch(`https://api.open-meteo.com/v1/forecast?latitude=${lat}&longitude=${lon}&current_weather=true&timezone=auto`);
          const data = await res.json();
          const time = data.current_weather.time;
          setWeather({
            location: { name: `Lat: ${lat.toFixed(2)}`, region: `Lon: ${lon.toFixed(2)}` },
            current: {
              temp_c: data.current_weather.temperature,
              condition: { text: `Wind: ${data.current_weather.windspeed} km/h` },
              time: dayjs(time).format('MMMM D, YYYY h:mm A')
            }
          });
        } catch {
          toast.error(t("weatherFailed"));
        }
      });
    }
  }, []);

  const fetchPrices = useCallback(async () => {
    try {
      // The data.gov.in key stays in the Rust API (GET /reference/market-prices).
      setMarketPrices(await apiClient.get<MarketPriceEntry[]>("/reference/market-prices"));
    } catch {
      console.error("Failed to fetch price data");
    }
  }, []);

  const fetchAllData = useCallback(async () => {
    setLoading(true);
    await Promise.all([
      fetchStats(),
      fetchClimate(),
      fetchPrices()
    ]);
    setLoading(false);
  }, [fetchClimate, fetchPrices, fetchStats]);

  useEffect(() => {
    if (user && !unauthorized) {
      void fetchAllData();
    }
  }, [fetchAllData, user, unauthorized]);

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
    { id: "overview", label: t("overview"), icon: LayoutDashboard, content: <FarmerOverview stats={stats!} weather={weather} marketPrices={marketPrices} showAllPrices={showAllPrices} setShowAllPrices={setShowAllPrices} onToolSelect={setSelectedSection} /> },
    { id: "inventory", label: t("inventory"), icon: Package, content: <InventoryView/> },
    { id: "work", label: t("workforce"), icon: Users, content: <WorkersView/> },
    { id: "soil", label: t("soilHealth"), icon: FlaskConical, content: <SoilHealthView /> },
    { id: "crop", label: t("cropAi"), icon: Sprout, content: <CropPredictionView /> },
    { id: "pest", label: t("pestForecast"), icon: Bug, content: <PestPredictionView /> },
  ];

  if (loading || !stats) {
    return (
      <div className="h-screen flex flex-col items-center justify-center gap-4 animate-pulse text-green-700">
        <div className="h-12 w-12 bg-green-500 rounded-2xl" />
        <p className="font-black text-xs uppercase tracking-widest">
          Syncing Farm Hub...
        </p>
      </div>
    );
  }

  return (
    <DashboardLayout
      sections={sections}
      selectedSection={selectedSection}
      setSelectedSection={setSelectedSection}
      title={t("farmerTitle")}
    />
  );
}
