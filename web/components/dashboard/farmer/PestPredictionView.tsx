"use client";

import React from "react";
import { useTranslations } from "next-intl";
import { Bug, Loader2 } from "lucide-react";
import { toast } from "sonner";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import { apiClient } from "@/lib/api-client";
import type { JobDto, MeDto } from "@/lib/api-schema";
import { FARM_ROLE } from '@/lib/constants/farm-role';
import { JOB_STATUS } from '@/lib/constants/job-status';
import { JOB_TYPE } from '@/lib/constants/job-type';

/** Values sent to the AI service (English); labels are translated. */
const CROPS = ["Rice", "Maize", "Wheat", "Cotton", "Sugarcane"] as const;
const STAGES = ["seedling", "vegetative", "flowering", "fruiting", "maturity"] as const;
const WEATHER = ["sunny", "cloudy", "rainy", "humid"] as const;
const SYMPTOMS = ["yellowing", "wilting", "spots", "holes", "mold", "rot", "stunted growth"] as const;
const CONFIDENCE = ["High", "Medium", "Low"] as const;

interface PestResult {
  prediction: string;
  confidenceLevel: string;
  preventionMethods: string[];
  treatmentOptions: string[];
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

const key = (v: string) => v.toLowerCase().replace(/[^a-z]/g, "");

export default function PestPredictionView() {
  const t = useTranslations("Pest");
  const tCrops = useTranslations("Crops");
  const tc = useTranslations("Common");
  const [loading, setLoading] = React.useState(false);
  const [result, setResult] = React.useState<PestResult | null>(null);
  const [formData, setFormData] = React.useState({
    cropType: CROPS[0] as string,
    location: "",
    growthStage: STAGES[0] as string,
    weather: WEATHER[0] as string,
    message: "",
    observedSymptoms: [] as string[],
  });

  const toggleSymptom = (s: string) => {
    setFormData((prev) => ({
      ...prev,
      observedSymptoms: prev.observedSymptoms.includes(s)
        ? prev.observedSymptoms.filter((item) => item !== s)
        : [...prev.observedSymptoms, s],
    }));
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    try {
      const farmId = await currentFarmId();
      const job = await apiClient.post<JobDto>("/jobs?wait=true", {
        job_type: JOB_TYPE.PEST_DIAGNOSIS.code,
        farm_id: farmId,
        input: {
          message: formData.message,
          crop_type: formData.cropType,
          location: formData.location,
          observed_symptoms: formData.observedSymptoms,
          growth_stage: formData.growthStage,
          weather: formData.weather,
        },
      });
      if (job.status !== JOB_STATUS.COMPLETED.code) {
        throw new Error(job.error ?? t("queued"));
      }
      const output =
        (job.result as {
          output?: {
            prediction?: string;
            confidence_level?: string;
            prevention_methods?: string[];
            treatment_options?: string[];
          };
        } | null)?.output ?? {};
      setResult({
        prediction: output.prediction ?? t("unknownPest"),
        confidenceLevel: output.confidence_level ?? "Low",
        preventionMethods: output.prevention_methods ?? [],
        treatmentOptions: output.treatment_options ?? [],
      });
      toast.success(t("done"));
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
    onChange: (v: string) => void,
  ) => (
    <div className="space-y-2">
      <Label htmlFor={id} className="text-xs font-semibold uppercase">{label}</Label>
      <Select onValueChange={onChange} defaultValue={value}>
        <SelectTrigger id={id}>
          <SelectValue placeholder={label} />
        </SelectTrigger>
        <SelectContent>
          {options.map((o) => (
            <SelectItem key={o.value} value={o.value}>{o.label}</SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );

  const confidence = (CONFIDENCE as readonly string[]).includes(result?.confidenceLevel ?? "")
    ? t(`confidenceLevels.${key(result!.confidenceLevel)}`)
    : result?.confidenceLevel;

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
              <Bug className="h-5 w-5 text-red-600" />
              {t("formTitle")}
            </CardTitle>
            <CardDescription>{t("formDescription")}</CardDescription>
          </CardHeader>
          <CardContent>
            <form onSubmit={handleSubmit} className="space-y-6">
              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                {select("pest-crop", t("crop"), formData.cropType, CROPS.map((c) => ({ value: c, label: tCrops(key(c)) })), (v) =>
                  setFormData({ ...formData, cropType: v }),
                )}
                {select("pest-stage", t("stage"), formData.growthStage, STAGES.map((s) => ({ value: s, label: t(`stages.${s}`) })), (v) =>
                  setFormData({ ...formData, growthStage: v }),
                )}
              </div>

              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                <div className="space-y-2">
                  <Label htmlFor="pest-location" className="text-xs font-semibold uppercase">{t("location")}</Label>
                  <Input
                    id="pest-location"
                    placeholder={t("locationPlaceholder")}
                    value={formData.location}
                    onChange={(e) => setFormData({ ...formData, location: e.target.value })}
                    required
                  />
                </div>
                {select("pest-weather", t("weather"), formData.weather, WEATHER.map((w) => ({ value: w, label: t(`weatherOptions.${w}`) })), (v) =>
                  setFormData({ ...formData, weather: v }),
                )}
              </div>

              <fieldset className="space-y-2">
                <legend className="text-xs font-semibold uppercase">{t("symptoms")}</legend>
                <div className="flex flex-wrap gap-2">
                  {SYMPTOMS.map((s) => {
                    const selected = formData.observedSymptoms.includes(s);
                    return (
                      <Badge
                        key={s}
                        role="checkbox"
                        aria-checked={selected}
                        tabIndex={0}
                        variant={selected ? "default" : "outline"}
                        className="cursor-pointer"
                        onClick={() => toggleSymptom(s)}
                        onKeyDown={(e) => (e.key === "Enter" || e.key === " ") && toggleSymptom(s)}
                      >
                        {t(`symptomOptions.${key(s)}`)}
                      </Badge>
                    );
                  })}
                </div>
              </fieldset>

              <div className="space-y-2">
                <Label htmlFor="pest-description" className="text-xs font-semibold uppercase">{t("description")}</Label>
                <Textarea
                  id="pest-description"
                  placeholder={t("descriptionPlaceholder")}
                  value={formData.message}
                  onChange={(e) => setFormData({ ...formData, message: e.target.value })}
                  required
                />
              </div>

              <Button type="submit" disabled={loading} className="w-full">
                {loading && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
                {loading ? t("analyzing") : t("submit")}
              </Button>
            </form>
          </CardContent>
        </Card>

        {result && (
          <Card className="bg-red-50 border-red-200">
            <CardHeader>
              <CardTitle className="text-red-900">{t("resultTitle")}</CardTitle>
              <CardDescription className="text-red-700">{t("confidence", { level: confidence ?? "" })}</CardDescription>
            </CardHeader>
            <CardContent className="space-y-4 text-sm text-red-800">
              <div className="text-2xl font-bold text-red-600">{result.prediction}</div>
              {result.treatmentOptions.length > 0 && (
                <div>
                  <p className="font-semibold mb-1">{t("treatment")}</p>
                  <ul className="list-disc list-inside space-y-1">
                    {result.treatmentOptions.map((o) => <li key={o}>{o}</li>)}
                  </ul>
                </div>
              )}
              {result.preventionMethods.length > 0 && (
                <div>
                  <p className="font-semibold mb-1">{t("prevention")}</p>
                  <ul className="list-disc list-inside space-y-1">
                    {result.preventionMethods.map((o) => <li key={o}>{o}</li>)}
                  </ul>
                </div>
              )}
            </CardContent>
          </Card>
        )}
      </div>
    </div>
  );
}
