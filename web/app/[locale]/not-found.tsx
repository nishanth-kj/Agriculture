import { useTranslations } from "next-intl";

import { Button } from "@/components/ui/button";
import { Link } from "@/i18n/navigation";

export default function NotFound() {
  const t = useTranslations("ErrorPage");
  const nav = useTranslations("Nav");
  return (
    <main className="flex min-h-[70vh] flex-col items-center justify-center gap-4 px-4 text-center">
      <p className="text-sm font-medium text-muted-foreground">404</p>
      <h1 className="text-2xl font-bold">{t("notFound")}</h1>
      <Button asChild>
        <Link href="/">{nav("home")}</Link>
      </Button>
    </main>
  );
}
