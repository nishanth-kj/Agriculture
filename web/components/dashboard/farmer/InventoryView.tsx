"use client";

import { useTranslations } from "next-intl";

import { useEffect, useState, useCallback, useMemo } from "react";
import {
  Plus,
  Trash2,
  Loader2,
  RefreshCw,
  Package,
  MapPin,
  TrendingUp,
  Boxes,
} from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogFooter,
  DialogDescription,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";

import { DataTable, Column } from "@/components/common/DataTable/DataTable";
import {
  InventoryItem,
  InventoryFormData,
  Pagination
} from "@/types";
import { StatusBadge } from "@/components/common/StatusBadge/StatusBadge";
import { STATUS } from "@/lib";
import { apiClient, type Page } from "@/lib/api-client";
import type { InventoryItemDto, MeDto } from "@/lib/api-schema";
import { PaginationModel } from "@/lib/models/pagination.model";
import { toast } from "sonner";
import { FARM_ROLE } from '@/lib/constants/farm-role';

/** Error code thrown when the user has no farm yet (translated in the component). */
const NO_FARM = "NO_FARM";

/** The farm this view works on: the first farm the user owns or manages (from /me). */
async function currentFarmId(): Promise<number> {
  const me = await apiClient.get<MeDto>("/me");
  const farm = me.farms.find((f) => f.role === FARM_ROLE.FARM_OWNER.code || f.role === FARM_ROLE.FARM_MANAGER.code) ?? me.farms[0];
  if (!farm) throw new Error(NO_FARM);
  return farm.farm_id;
}

export default function InventoryView() {
  const t = useTranslations("Inventory");
  const tc = useTranslations("Common");
  const errorText = useCallback(
    (err: unknown, fallback: string) =>
      err instanceof Error ? (err.message === NO_FARM ? tc("noFarm") : err.message) : fallback,
    [tc],
  );
  const [data, setData] = useState<InventoryItem[]>([]);
  const [pagination, setPagination] = useState<PaginationModel>(new PaginationModel());
  const [loading, setLoading] = useState(true);
  const [refreshKey, setRefreshKey] = useState(0);

  const [isDialogOpen, setIsDialogOpen] = useState(false);
  const [isDeleteAlertOpen, setIsDeleteAlertOpen] = useState(false);
  const [itemToDelete, setItemToDelete] = useState<string | null>(null);
  const [isSaving, setIsSaving] = useState(false);

  const [formData, setFormData] = useState<InventoryFormData>({
    name: "",
    category: "",
    quantity: "",
    unit: "units",
  });

  const fetchData = useCallback(async (page?: number, size?: number, sortOrder?: string, sortBy?: string) => {
    setLoading(true);
    try {
      const pageNumber = page ?? pagination.page;
      const pageSize = size ?? pagination.size;
      const farmId = await currentFarmId();
      const resp = {
        data: await apiClient.get<Page<InventoryItemDto>>(
          `/farms/${farmId}/inventory?limit=${pageSize}&offset=${(pageNumber - 1) * pageSize}`,
        ),
      };
      void sortOrder;
      void sortBy;

      if (!resp?.data?.items) {
        setData([]);
        return;
      }

      const mapped: InventoryItem[] = resp.data.items.map((item) => ({
        id: String(item.id),
        name: item.name,
        category: item.location || t("general"),
        quantity: item.quantity,
        unit: "units",
        status: STATUS.ACTIVE.code,
        createdAt: new Date(item.created_at * 1000),
      }));

      setData(mapped);
      const { total, limit } = resp.data;
      setPagination(prev => prev.clone().updateFromResponse({
        page: pageNumber,
        size: limit,
        total,
        totalPages: Math.ceil(total / limit),
      } as Pagination));
    } catch (err: unknown) {
      toast.error(errorText(err, t("fetchFailed")));
    } finally {
      setLoading(false);
    }
  }, [pagination.page, pagination.size, pagination.sortBy, pagination.sortOrder, t, errorText]);

  useEffect(() => {
    fetchData();
  }, [fetchData,refreshKey]); // Remove fetchData from deps to avoid loop weight

  const handlePaginationChange = (page: number, size: number, sortBy?: string, sortOrder?: 'asc' | 'desc') => {
    void fetchData(page, size, sortOrder, sortBy);
  };

  const handleInputChange = (field: keyof InventoryFormData, value: string | number) => {
    setFormData(prev => ({ ...prev, [field]: value }));
  };

  const handleSave = async () => {
    if (!formData.name.trim() || !formData.category.trim() || !formData.quantity) {
      toast.error(t("fillRequired"));
      return;
    }

    setIsSaving(true);
    try {
      const farmId = await currentFarmId();
      await apiClient.post(`/farms/${farmId}/inventory`, {
        name: formData.name,
        quantity: Number(formData.quantity),
        location: formData.category,
        cost: 0,
        selling_price: 0,
      });

      toast.success(t("added"));
      setRefreshKey(prev => prev + 1);
      setIsDialogOpen(false);
      resetForm();
    } catch (err: unknown) {
      toast.error(errorText(err, t("saveFailed")));
    } finally {
      setIsSaving(false);
    }
  };

  const resetForm = () => {
    setFormData({
      name: "",
      category: "",
      quantity: "",
      unit: "units",
    });
  };

  const handleDelete = async (id: string) => {
    try {
      const farmId = await currentFarmId();
      await apiClient.delete(`/farms/${farmId}/inventory/${parseInt(id)}`);

      toast.success(t("deleted"));
      setRefreshKey(prev => prev + 1);
    } catch (err: unknown) {
      toast.error(errorText(err, t("deleteFailed")));
    }
  };

  const columns = useMemo<Column<InventoryItem>[]>(() => [
    {
      key: "name",
      header: t("colName"),
      sortable: true,
      searchable: true,
      render: (row) => (
        <div className="flex items-center gap-2">
          <Package className="h-4 w-4 text-muted-foreground" />
          <span className="font-medium text-foreground">{row.name}</span>
        </div>
      )
    },
    {
      key: "category",
      header: t("colLocation"),
      render: (row) => (
        <div className="flex items-center gap-1.5 text-muted-foreground text-xs">
          <MapPin className="h-3 w-3" />
          {row.category}
        </div>
      )
    },
    {
      key: "quantity",
      header: t("colQuantity"),
      render: (row) => (
        <span className="font-semibold">{row.quantity} <span className="text-[10px] text-muted-foreground uppercase">{row.unit}</span></span>
      ),
    },
    {
      key: "status",
      header: t("colStatus"),
      render: (row) => {
        if (row.status === STATUS.ACTIVE.code) return <StatusBadge label={tc("active")} variant="success" />;
        if (row.status === STATUS.INACTIVE.code) return <StatusBadge label={tc("inactive")} variant="danger" />;
        return <StatusBadge label={tc("unknown")} variant="neutral" />;
      },
    },
    {
      key: "id",
      header: t("colActions"),
      render: (row) => (
        <Button
          variant="ghost"
          size="sm"
          className="h-8 w-8 p-0"
          aria-label={t("delete")}
          onClick={() => {
            setItemToDelete(row.id);
            setIsDeleteAlertOpen(true);
          }}
        >
          <Trash2 className="h-4 w-4 text-muted-foreground hover:text-destructive transition-colors" />
        </Button>
      ),
    },
  ], [t, tc]);

  return (
    <div className="space-y-6">
      <div className="flex flex-col md:flex-row md:items-center justify-between gap-4">
        <div>
          <h1 className="text-3xl font-bold tracking-tight">{t("title")}</h1>
          <p className="text-muted-foreground mt-1">{t("subtitle")}</p>
        </div>

        <div className="flex gap-2">
          <Button onClick={() => setIsDialogOpen(true)} className="gap-2">
            <Plus className="h-4 w-4" /> {t("add")}
          </Button>
          <Button
            variant="outline"
            size="icon"
            onClick={() => setRefreshKey(k => k + 1)}
            disabled={loading}
            aria-label={tc("refresh")}
          >
            <RefreshCw className={`h-4 w-4 ${loading ? 'animate-spin' : ''}`} />
          </Button>
        </div>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        {[
          { label: t("statTotal"), val: pagination.total, icon: Boxes },
          { label: t("statActive"), val: data.filter(i => i.status === STATUS.ACTIVE.code).length, icon: TrendingUp },
          { label: t("statLocations"), val: new Set(data.map(i => i.category)).size, icon: MapPin },
        ].map((stat) => (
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
        <CardHeader className="pb-3">
          <CardTitle className="text-lg">{t("listTitle")}</CardTitle>
        </CardHeader>
        <CardContent>
          <DataTable
            columns={columns}
            data={data}
            keyExtractor={(row) => row.id}
            loading={loading}
            manualPagination={true}
            totalRecords={pagination.total}
            onPaginationChange={handlePaginationChange}
          />
        </CardContent>
      </Card>

      {/* Add Dialog */}
      <Dialog open={isDialogOpen} onOpenChange={(open) => {
        setIsDialogOpen(open);
        if (!open) resetForm();
      }}>
        <DialogContent className="sm:max-w-[425px]">
          <DialogHeader>
            <DialogTitle>{t("dialogTitle")}</DialogTitle>
            <DialogDescription>
              {t("dialogDescription")}
            </DialogDescription>
          </DialogHeader>

          <div className="grid gap-4 py-4">
            <div className="grid gap-2">
              <Label htmlFor="name">{t("fieldName")}</Label>
              <Input
                id="name"
                placeholder={t("fieldNamePlaceholder")}
                value={formData.name}
                onChange={e => handleInputChange("name", e.target.value)}
              />
            </div>

            <div className="grid grid-cols-2 gap-4">
              <div className="grid gap-2">
                <Label htmlFor="category">{t("fieldLocation")}</Label>
                <Input
                  id="category"
                  placeholder={t("fieldLocationPlaceholder")}
                  value={formData.category}
                  onChange={e => handleInputChange("category", e.target.value)}
                />
              </div>
              <div className="grid gap-2">
                <Label htmlFor="quantity">{t("colQuantity")}</Label>
                <Input
                  id="quantity"
                  type="number"
                  placeholder="0"
                  value={formData.quantity}
                  onChange={e => handleInputChange("quantity", e.target.value)}
                />
              </div>
            </div>
          </div>

          <DialogFooter>
            <Button onClick={handleSave} disabled={isSaving}>
              {isSaving && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
              {t("save")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      {/* Delete Confirmation */}
      <AlertDialog open={isDeleteAlertOpen} onOpenChange={setIsDeleteAlertOpen}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>{t("deleteTitle")}</AlertDialogTitle>
            <AlertDialogDescription>
              {t("deleteDescription")}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>{tc("cancel")}</AlertDialogCancel>
            <AlertDialogAction
              className="bg-destructive hover:bg-destructive/90"
              onClick={() => {
                if (itemToDelete) handleDelete(itemToDelete);
              }}
            >
              {t("deleteConfirm")}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  );
}