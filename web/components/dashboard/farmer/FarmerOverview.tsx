"use client";

import React from "react";
import { useFormatter, useTranslations } from "next-intl";
import { ChevronDown, MapPin, Package, Sun, TrendingUp, Users as UsersIcon, Wallet } from "lucide-react";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { FarmerDashboardViewProps } from "@/types";

const SERVICES = [
  { id: "soil", icon: "🧪" },
  { id: "crop", icon: "🌾" },
  { id: "pest", icon: "🐛" },
] as const;

export default function FarmerOverview({
  stats,
  weather,
  marketPrices,
  showAllPrices,
  setShowAllPrices,
  onToolSelect,
}: FarmerDashboardViewProps & { onToolSelect?: (id: string) => void }) {
  const t = useTranslations("FarmerOverview");
  const format = useFormatter();
  if (!stats) return null;

  const rupees = (value: number) =>
    format.number(value || 0, { style: "currency", currency: "INR", maximumFractionDigits: 0 });
  const displayedPrices = showAllPrices ? marketPrices : marketPrices.slice(0, 5);

  const cards = [
    { label: t("revenue"), val: rupees(stats.revenue), icon: TrendingUp },
    { label: t("costs"), val: rupees(stats.cost), icon: Wallet },
    { label: t("inventory"), val: format.number(stats.inventoryCount || 0), icon: Package },
    { label: t("labour"), val: format.number(stats.labourCount || 0), icon: UsersIcon },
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

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <Sun className="h-5 w-5 text-amber-500" />
              {t("weatherTitle")}
            </CardTitle>
            {weather && (
              <CardDescription className="flex items-center gap-1">
                <MapPin className="h-3 w-3" />
                {weather.location.name}, {weather.location.region}
              </CardDescription>
            )}
          </CardHeader>
          <CardContent>
            {weather ? (
              <div className="space-y-4">
                <div className="text-4xl font-bold">{weather.current.temp_c}°C</div>
                <div className="grid grid-cols-2 gap-4 pt-4 border-t">
                  <div>
                    <p className="text-sm text-muted-foreground font-medium">{t("condition")}</p>
                    <p className="font-semibold">{weather.current.condition.text}</p>
                  </div>
                  <div>
                    <p className="text-sm text-muted-foreground font-medium">{t("updated")}</p>
                    <p className="font-semibold text-sm">{weather.current.time}</p>
                  </div>
                </div>
              </div>
            ) : (
              <div className="py-8 flex text-sm text-muted-foreground items-center justify-center animate-pulse">
                {t("weatherLoading")}
              </div>
            )}
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>{t("pricesTitle")}</CardTitle>
            <CardDescription>{t("pricesSource")}</CardDescription>
          </CardHeader>
          <CardContent>
            {marketPrices.length === 0 ? (
              <p className="py-8 text-center text-sm text-muted-foreground">{t("noPrices")}</p>
            ) : (
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>{t("commodity")}</TableHead>
                    <TableHead>{t("price")}</TableHead>
                    <TableHead>{t("market")}</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {displayedPrices.map((price, i) => (
                    <TableRow key={`${price.commodity}-${price.market}-${i}`}>
                      <TableCell className="font-medium">{price.commodity}</TableCell>
                      <TableCell>{rupees(price.value)}</TableCell>
                      <TableCell className="text-muted-foreground">{price.market}</TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            )}
            {!showAllPrices && marketPrices.length > 5 && (
              <button
                onClick={() => setShowAllPrices && setShowAllPrices(true)}
                className="w-full mt-4 flex items-center justify-center gap-1 text-sm text-muted-foreground hover:text-foreground transition-colors"
              >
                {t("viewMore")} <ChevronDown className="h-4 w-4" />
              </button>
            )}
          </CardContent>
        </Card>
      </div>

      <div className="space-y-4 pt-4">
        <h2 className="text-xl font-bold tracking-tight">{t("servicesTitle")}</h2>
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
          {SERVICES.map((service) => (
            <Card
              key={service.id}
              role="button"
              tabIndex={0}
              className="group cursor-pointer hover:bg-accent transition-colors"
              onClick={() => onToolSelect && onToolSelect(service.id)}
              onKeyDown={(e) => e.key === "Enter" && onToolSelect && onToolSelect(service.id)}
            >
              <CardHeader>
                <div className="text-3xl mb-2" aria-hidden>{service.icon}</div>
                <CardTitle className="text-lg">{t(`services.${service.id}.name`)}</CardTitle>
                <CardDescription>{t(`services.${service.id}.description`)}</CardDescription>
              </CardHeader>
            </Card>
          ))}
        </div>
      </div>
    </div>
  );
}
