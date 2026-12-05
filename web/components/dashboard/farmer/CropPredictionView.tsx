"use client";

import React from "react";
import { toast } from "sonner";
import { apiClient } from "@/lib/api-client";
import type { JobDto, MeDto } from "@/lib/api-schema";
import { SEASONS } from "@/lib/constants/seasons";
import { STATES } from "@/lib/constants/states";
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
  CardDescription,
} from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Sprout, Loader2 } from "lucide-react";

const CROPS = [
  "Rice", "Maize", "Wheat", "Chickpea", "Kidneybeans", "Pigeonpeas", "Mothbeans", "Mung-Bean",
  "Blackgram", "Lentil", "Pomegranate", "Banana", "Mango", "Grapes", "Watermelon", "Muskmelon",
  "Apple", "Orange", "Papaya", "Coconut", "Cotton", "Jute", "Coffee",
];

/** Parsed fields of the `crop_yield` job result (see the AI contract). */
interface YieldResult {
  yield_per_hectare?: string | null;
  total_yield?: string | null;
  profitability?: string | null;
  techniques?: string | null;
}

/** The farm this view works on: the first farm the user owns or manages (from /me). */
async function currentFarmId(): Promise<number> {
  const me = await apiClient.get<MeDto>("/me");
  const farm = me.farms.find((f) => f.role === "farm_owner" || f.role === "farm_manager") ?? me.farms[0];
  if (!farm) throw new Error("You are not a member of any farm yet");
  return farm.farm_id;
}

export default function CropPredictionView() {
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
        job_type: "crop_yield",
        farm_id: farmId,
        input: {
          crop: formData.crop,
          season: formData.season,
          state: formData.state,
          area_hectares: parseFloat(formData.area_hectares),
        },
      });
      if (job.status === "COMPLETED") {
        setResult((job.result as { parsed?: YieldResult } | null)?.parsed ?? {});
        toast.success("Yield prediction calculated");
      } else if (job.status === "FAILED" || job.status === "DEAD") {
        throw new Error(job.error ?? "Yield prediction failed");
      } else {
        toast.info("Yield prediction is queued; check back in a moment.");
      }
    } catch (err: unknown) {
      toast.error(err instanceof Error ? err.message : "Yield prediction failed");
    } finally {
      setLoading(false);
    }
  };

  const select = (
    label: string,
    value: string,
    options: string[],
    onChange: (value: string) => void,
  ) => (
    <div className="space-y-2">
      <Label className="text-xs font-semibold uppercase">{label}</Label>
      <Select onValueChange={onChange} defaultValue={value}>
        <SelectTrigger>
          <SelectValue placeholder={`Select ${label.toLowerCase()}`} />
        </SelectTrigger>
        <SelectContent>
          {options.map((o) => (
            <SelectItem key={o} value={o}>
              {o}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-3xl font-bold tracking-tight">Crop Yield Prediction</h1>
        <p className="text-muted-foreground mt-1">
          AI-powered yield forecasting for your crop, season and region.
        </p>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        <Card className="lg:col-span-2">
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <Sprout className="h-5 w-5 text-green-600" />
              Prediction Parameters
            </CardTitle>
            <CardDescription>
              Your latest soil test is included automatically when you have one.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <form onSubmit={handleSubmit} className="space-y-6">
              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                {select("Crop", formData.crop, CROPS, (crop) => setFormData((p) => ({ ...p, crop })))}
                {select(
                  "Season",
                  formData.season,
                  Object.values(SEASONS).map((s) => s.value),
                  (season) => setFormData((p) => ({ ...p, season })),
                )}
                {select(
                  "State",
                  formData.state,
                  Object.values(STATES).map((s) => s.value),
                  (state) => setFormData((p) => ({ ...p, state })),
                )}
                <div className="space-y-2">
                  <Label className="text-xs font-semibold uppercase">Area (hectares)</Label>
                  <Input
                    name="area_hectares"
                    type="number"
                    step="0.01"
                    min="0.01"
                    placeholder="ha"
                    value={formData.area_hectares}
                    onChange={(e) => setFormData((p) => ({ ...p, area_hectares: e.target.value }))}
                    required
                  />
                </div>
              </div>

              <Button type="submit" disabled={loading} className="w-full">
                {loading && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
                {loading ? "Calculating..." : "Generate Prediction"}
              </Button>
            </form>
          </CardContent>
        </Card>

        {result && (
          <Card className="bg-green-50 border-green-200">
            <CardHeader>
              <CardTitle className="text-green-900">Predicted Yield</CardTitle>
              <CardDescription className="text-green-700">
                {formData.crop}, {formData.season}, {formData.state}
              </CardDescription>
            </CardHeader>
            <CardContent className="space-y-3 text-green-800">
              <div className="text-3xl font-bold text-green-600">
                {result.yield_per_hectare ?? "—"}
                <span className="text-lg text-green-700 ml-2">per hectare</span>
              </div>
              {result.total_yield && <p className="text-sm">Total: {result.total_yield}</p>}
              {result.profitability && <p className="text-sm">Profitability: {result.profitability}</p>}
              {result.techniques && <p className="text-sm">Techniques: {result.techniques}</p>}
            </CardContent>
          </Card>
        )}
      </div>
    </div>
  );
}
