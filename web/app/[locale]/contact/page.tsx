"use client";

import { useState } from "react";
import { useTranslations } from "next-intl";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";

export default function ContactPage() {
  const t = useTranslations("Contact");
  const [formData, setFormData] = useState({ name: "", email: "", message: "" });

  const handleChange = (e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>) => {
    const { name, value } = e.target;
    setFormData((prev) => ({ ...prev, [name]: value }));
  };

  const handleSubmit = (e: React.FormEvent<HTMLFormElement>) => {
    e.preventDefault();
  };

  return (
    <section className="relative bg-green-50 min-h-screen py-12 flex items-center justify-center">
      <div className="absolute top-0 left-0 w-full h-full bg-green-200 opacity-20 z-0"></div>
      <div className="absolute top-0 left-0 w-1/3 h-1/3 bg-yellow-200 rounded-full mix-blend-multiply filter blur-3xl opacity-40"></div>
      <div className="absolute bottom-0 right-0 w-1/3 h-1/3 bg-green-300 rounded-full mix-blend-multiply filter blur-3xl opacity-40"></div>

      <div className="container mx-auto px-6 lg:px-12 z-10 relative flex flex-col items-center">
        <div className="w-full bg-white p-6 shadow-md rounded-lg max-w-lg">
          <h1 className="text-3xl lg:text-4xl font-bold text-center text-green-800 mb-6">{t("title")}</h1>
          <form onSubmit={handleSubmit}>
            <div className="mb-4">
              <Label htmlFor="name" className="mb-2 block">{t("name")}</Label>
              <Input type="text" id="name" name="name" value={formData.name} onChange={handleChange} placeholder={t("namePlaceholder")} required />
            </div>
            <div className="mb-4">
              <Label htmlFor="email" className="mb-2 block">{t("email")}</Label>
              <Input type="email" id="email" name="email" value={formData.email} onChange={handleChange} placeholder={t("emailPlaceholder")} required />
            </div>
            <div className="mb-4">
              <Label htmlFor="message" className="mb-2 block">{t("message")}</Label>
              <Textarea id="message" name="message" value={formData.message} onChange={handleChange} rows={4} placeholder={t("messagePlaceholder")} required />
            </div>
            <Button type="submit">{t("send")}</Button>
          </form>
        </div>

        <div className="w-full text-center mt-8 lg:mt-12 lg:px-8">
          <h2 className="text-2xl font-semibold text-green-800 mb-4">{t("hearTitle")}</h2>
          <p className="text-sm text-gray-700 mb-4">{t("hearBody")}</p>
          <p className="text-sm text-gray-700 mb-6">{t("community")}</p>
        </div>
      </div>
    </section>
  );
}
