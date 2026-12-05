import type { MetadataRoute } from "next";

/** Web app manifest: installable on phones, with the brand colour and icon. */
export default function manifest(): MetadataRoute.Manifest {
  return {
    name: "AgriTech: farm management and crop advice",
    short_name: "AgriTech",
    description:
      "Farm inventory, soil analysis, crop and yield advice, pest diagnosis and reminders for farmers.",
    start_url: "/",
    display: "standalone",
    background_color: "#ffffff",
    theme_color: "#14532d",
    categories: ["agriculture", "productivity", "business"],
    icons: [{ src: "/icon.svg", sizes: "any", type: "image/svg+xml", purpose: "any" }],
  };
}
