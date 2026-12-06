"use client";

import React from "react";
import { useTranslations } from "next-intl";
import { Loader2, Sprout } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { apiClient } from "@/lib/api-client";
import type { JobDto, MeDto } from "@/lib/api-schema";
import { SEASONS } from "@/lib/constants/seasons";
import { STATES } from "@/lib/constants/states";
import { FARM_ROLE } from '@/lib/constants/farm-role';
import { JOB_STATUS } from '@/lib/constants/job-status';
import { JOB_TYPE } from '@/lib/constants/job-type';

/** Crop names as the AI service expects them; the label shown is translated (Crops.*). */
const CROPS = [
  "Rice", "Maize", "Wheat", "Chickpea", "Kidneybeans", "Pigeonpeas", "Mothbeans", "Mung-Bean",
  "Blackgram", "Lentil", "Pomegranate", "Banana", "Mango", "Grapes", "Watermelon", "Muskmelon",
  "Apple", "Orange", "Papaya", "Coconut", "Cotton", "Jute", "Coffee",
];

/** Season values sent to the API → message key. */
const SEASON_KEYS: Record<string, string> = {
  Kharif: "kharif",
  Rabi: "rabi",
  Summer: "summer",
  "Whole Year": "wholeYear",
};

/** Parsed fields of the `crop_yield` job result (see the AI contract). */
interface YieldResult {
  yield_per_hectare?: string | null;
  total_yield?: string | null;
  profitability?: string | null;
  techniques?: string | null;
}

/** Error code thrown when the user has no farm yet (translated in the component). */
const NO_FARM = "NO_FARM";

/** The farm this view works on: the first farm the user owns or manages (from /me). */
async function currentFarmId(): Promise<number> {
  const me = await apiClient.get<MeDto>("/me");
  const farm = me.farms.find((f) => f.role === FARM_ROLE.FARM_OWNER.code || f.role === FARM_ROLE.FARM_MANAGER.code) ?? me.farms[0];
  if (!farm) throw new Error(NO_FARM);
  return farm.farm_id;
}

const cropKey = (crop: string) => crop.toLowerCase().replace(/[^a-z]/g, "");

export default function CropPredictionView() {
  const t = useTranslations("CropYield");
  const tCrops = useTranslations("Crops");
  const tc = useTranslations("Common");
  const [loading, setLoading] = React.useState(false);
  const [formData, setFormData] = React.useState({
    crop: CROPS[0],
    season: SEASONS.KHARIF.value,
    state: STATES.KARNATAKA.value,
    area_hectares: "",
  });
  const [result, setResult] = React.useState<YieldResult | null>(null);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    try {
      const farmId = await currentFarmId();
      const job = await apiClient.post<JobDto>("/jobs?wait=true", {
        job_type: JOB_TYPE.CROP_YIELD.code,
        farm_id: farmId,
        input: {
          crop: formData.crop,
          season: formData.season,
          state: formData.state,
          area_hectares: parseFloat(formData.area_hectares),
        },
      });
      if (job.status === JOB_STATUS.COMPLETED.code) {
        setResult((job.result as { parsed?: YieldResult } | null)?.parsed ?? {});
        toast.success(t("done"));
      } else if (job.status === JOB_STATUS.FAILED.code || job.status === JOB_STATUS.DEAD.code) {
        throw new Error(job.error ?? t("failed"));
      } else {
        toast.info(t("queued"));
      }
    } catch (err: unknown) {
      toast.error(err instanceof Error ? (err.message === NO_FARM ? tc("noFarm") : err.message) : t("failed"));
    } finally {
      setLoading(false);
    }
  };

  const select = (
    id: string,
    label: string,
    value: string,
    options: { value: string; label: string }[],
    onChange: (value: string) => void,
  ) => (
    <div className="space-y-2">
      <Label htmlFor={id} className="text-xs font-semibold uppercase">{label}</Label>
      <Select onValueChange={onChange} defaultValue={value}>
        <SelectTrigger id={id}>
          <SelectValue placeholder={label} />
        </SelectTrigger>
        <SelectContent>
          {options.map((o) => (
            <SelectItem key={o.value} value={o.value}>
              {o.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );

  const seasonLabel = (v: string) => (SEASON_KEYS[v] ? t(`seasons.${SEASON_KEYS[v]}`) : v);

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-3xl font-bold tracking-tight">{t("title")}</h1>
        <p className="text-muted-foreground mt-1">{t("subtitle")}</p>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        <Card className="lg:col-span-2">
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <Sprout className="h-5 w-5 text-green-600" />
              {t("formTitle")}
            </CardTitle>
            <CardDescription>{t("formDescription")}</CardDescription>
          </CardHeader>
          <CardContent>
            <form onSubmit={handleSubmit} className="space-y-6">
              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                {select(
                  "crop",
                  t("crop"),
                  formData.crop,
                  CROPS.map((c) => ({ value: c, label: tCrops(cropKey(c)) })),
                  (crop) => setFormData((p) => ({ ...p, crop })),
                )}
                {select(
                  "season",
                  t("season"),
                  formData.season,
                  Object.values(SEASONS).map((s) => ({ value: s.value, label: seasonLabel(s.value) })),
                  (season) => setFormData((p) => ({ ...p, season })),
                )}
                {select(
                  "state",
                  t("state"),
                  formData.state,
                  Object.values(STATES).map((s) => ({ value: s.value, label: s.value })),
                  (state) => setFormData((p) => ({ ...p, state })),
                )}
                <div className="space-y-2">
                  <Label htmlFor="area" className="text-xs font-semibold uppercase">{t("area")}</Label>
                  <Input
                    id="area"
                    name="area_hectares"
                    type="number"
                    step="0.01"
                    min="0.01"
                    inputMode="decimal"
                    placeholder={t("areaPlaceholder")}
                    value={formData.area_hectares}
                    onChange={(e) => setFormData((p) => ({ ...p, area_hectares: e.target.value }))}
                    required
                  />
                </div>
              </div>

              <Button type="submit" disabled={loading} className="w-full">
                {loading && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
                {loading ? t("calculating") : t("submit")}
              </Button>
            </form>
          </CardContent>
        </Card>

        {result && (
          <Card className="bg-green-50 border-green-200">
            <CardHeader>
              <CardTitle className="text-green-900">{t("resultTitle")}</CardTitle>
              <CardDescription className="text-green-700">
                {tCrops(cropKey(formData.crop))}, {seasonLabel(formData.season)}, {formData.state}
              </CardDescription>
            </CardHeader>
            <CardContent className="space-y-3 text-green-800">
              <div className="text-3xl font-bold text-green-600">
                {result.yield_per_hectare ?? "—"}
                <span className="text-lg text-green-700 ml-2">{t("perHectare")}</span>
              </div>
              {result.total_yield && <p className="text-sm">{t("total", { value: result.total_yield })}</p>}
              {result.profitability && <p className="text-sm">{t("profitability", { value: result.profitability })}</p>}
              {result.techniques && <p className="text-sm">{t("techniques", { value: result.techniques })}</p>}
            </CardContent>
          </Card>
        )}
      </div>
    </div>
  );
}
