"use client";

import React, { useCallback, useEffect } from "react";
import { useFormatter, useTranslations } from "next-intl";
import { Beaker, Loader2 } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { apiClient, type Page } from "@/lib/api-client";
import type { JobDto, MeDto, SoilTestDto } from "@/lib/api-schema";
import { FARM_ROLE } from '@/lib/constants/farm-role';
import { JOB_STATUS } from '@/lib/constants/job-status';
import { JOB_TYPE } from '@/lib/constants/job-type';

/** Error code thrown when the user has no farm yet (translated in the component). */
const NO_FARM = "NO_FARM";

/** The farm this view works on: the first farm the user owns or manages (from /me). */
async function currentFarmId(): Promise<number> {
  const me = await apiClient.get<MeDto>("/me");
  const farm = me.farms.find((f) => f.role === FARM_ROLE.FARM_OWNER.code || f.role === FARM_ROLE.FARM_MANAGER.code) ?? me.farms[0];
  if (!farm) throw new Error(NO_FARM);
  return farm.farm_id;
}

/** The 12 soil-test parameters the fertility model needs, in display order. */
const FIELDS = ["N", "P", "K", "pH", "EC", "OC", "S", "Zn", "Fe", "Cu", "Mn", "B"] as const;
type Field = (typeof FIELDS)[number];
type SoilForm = Partial<Record<Field | "fertility_class" | "confidence", string>>;

/** Model output class → message key. */
const CLASS_KEYS: Record<string, string> = {
  "Less Fertile": "lessFertile",
  Fertile: "fertile",
  "Highly Fertile": "highlyFertile",
};

export default function SoilHealthView() {
  const t = useTranslations("Soil");
  const tc = useTranslations("Common");
  const format = useFormatter();
  const [loading, setLoading] = React.useState(false);
  const [formData, setFormData] = React.useState<SoilForm>({});

  const errorText = useCallback(
    (err: unknown, fallback: string) =>
      err instanceof Error ? (err.message === NO_FARM ? tc("noFarm") : err.message || fallback) : fallback,
    [tc],
  );

  useEffect(() => {
    const loadLatest = async () => {
      try {
        const farmId = await currentFarmId();
        const latest = (await apiClient.get<Page<SoilTestDto>>(`/farms/${farmId}/soil-tests?limit=1`)).items[0];
        if (latest) {
          setFormData({
            ...Object.fromEntries(Object.entries(latest.parameters).map(([k, v]) => [k, String(v)])),
            fertility_class: latest.fertility_class,
            confidence: String(latest.confidence),
          });
        }
      } catch {
        // No earlier soil test: the form starts empty.
      }
    };
    loadLatest();
  }, []);

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const { name, value } = e.target;
    setFormData((prev) => ({ ...prev, [name]: value }));
  };

  const handleSubmit = async () => {
    const missing = FIELDS.filter((key) => !formData[key] || isNaN(parseFloat(formData[key]!)));
    if (missing.length > 0) {
      toast.error(t("fillAll", { fields: missing.join(", ") }));
      return;
    }

    setLoading(true);
    try {
      const input = Object.fromEntries(FIELDS.map((key) => [key, parseFloat(formData[key]!)]));
      const farmId = await currentFarmId();
      const job = await apiClient.post<JobDto>("/jobs?wait=true", { job_type: JOB_TYPE.SOIL_FERTILITY.code, farm_id: farmId, input });
      if (job.status === JOB_STATUS.COMPLETED.code) {
        const output = (job.result as { output?: { fertility_class?: string; confidence?: number } } | null)?.output ?? {};
        setFormData((prev) => ({
          ...prev,
          fertility_class: output.fertility_class ?? "",
          confidence: String(output.confidence ?? ""),
        }));
        toast.success(t("done"));
      } else if (job.status === JOB_STATUS.FAILED.code || job.status === JOB_STATUS.DEAD.code) {
        throw new Error(job.error ?? t("failed"));
      } else {
        toast.info(t("queued"));
      }
    } catch (err: unknown) {
      toast.error(errorText(err, t("failed")));
    } finally {
      setLoading(false);
    }
  };

  const fertility = formData.fertility_class;
  const classKey = fertility ? CLASS_KEYS[fertility] : undefined;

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
              <Beaker className="h-5 w-5 text-blue-600" />
              {t("parametersTitle")}
            </CardTitle>
            <CardDescription>{t("parametersDescription")}</CardDescription>
          </CardHeader>
          <CardContent>
            <div className="grid grid-cols-2 md:grid-cols-3 gap-4 mb-6">
              {FIELDS.map((key) => (
                <div key={key} className="space-y-2">
                  <Label htmlFor={`soil-${key}`} className="text-xs font-semibold">
                    {key} <span className="font-normal text-muted-foreground">· {t(`fields.${key}`)}</span>
                  </Label>
                  <Input
                    id={`soil-${key}`}
                    name={key}
                    type="number"
                    step="0.01"
                    inputMode="decimal"
                    placeholder="0.00"
                    value={formData[key] || ""}
                    onChange={handleChange}
                  />
                </div>
              ))}
            </div>

            <Button onClick={handleSubmit} disabled={loading} className="w-full">
              {loading && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
              {loading ? t("analyzing") : t("analyze")}
            </Button>
          </CardContent>
        </Card>

        {fertility && (
          <Card className="bg-green-50 border-green-200">
            <CardHeader>
              <CardTitle className="text-green-900">{t("resultTitle")}</CardTitle>
              <CardDescription className="text-green-700">{t("resultDescription")}</CardDescription>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="text-4xl font-bold text-green-600">
                {classKey ? t(`classes.${classKey}`) : fertility}
              </div>
              {formData.confidence && (
                <p className="text-sm text-green-700">
                  {t("confidence", {
                    value: format.number(parseFloat(formData.confidence), { style: "percent", maximumFractionDigits: 1 }),
                  })}
                </p>
              )}
            </CardContent>
          </Card>
        )}
      </div>
    </div>
  );
}
