"use client";

import { useEffect, useState } from "react";
import Image from "next/image";
import { useTranslations } from "next-intl";
import { FaBullseye, FaGithub, FaRocket } from "react-icons/fa";

import Shivamurthy from "@/assets/Shivamurthy.png";
import Guide from "@/assets/Akshatha M.png";
import { GithubProfile } from "@/types";

/** Team members; `roleKey` points at About.roles.* in the messages. */
const TEAM = [
  { name: "Nishanth K J", roleKey: "lead", github: "https://github.com/nishanth-kj" },
  { name: "Likith D", roleKey: "frontend", github: "https://github.com/likithsurya23" },
  { name: "Harshavardhan T", roleKey: "backend", github: "https://github.com/S-harshavardhana" },
  { name: "Skanda P M", roleKey: "design", github: "https://github.com/Sk2003pm" },
] as const;

export default function AboutPage() {
  const t = useTranslations("About");
  const [githubData, setGithubData] = useState<GithubProfile[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const load = async () => {
      const data = await Promise.all(
        TEAM.map(async (member) => {
          const response = await fetch(`https://api.github.com/users/${member.github.split("/").pop()}`);
          const profile = await response.json();
          return {
            name: member.name,
            role: member.roleKey,
            avatarUrl: profile.avatar_url,
            bio: profile.bio,
            publicRepos: profile.public_repos,
            githubUrl: member.github,
          };
        }),
      );
      setGithubData(data);
      setLoading(false);
    };
    load();
  }, []);

  return (
    <section className="relative bg-gray-50 py-12">
      <div className="absolute top-0 left-0 w-full h-full bg-green-200 opacity-20 z-0"></div>
      <div className="absolute top-0 left-0 w-1/4 h-1/4 bg-yellow-200 rounded-full mix-blend-multiply filter blur-3xl opacity-40"></div>
      <div className="absolute bottom-0 right-0 w-1/4 h-1/4 bg-green-300 rounded-full mix-blend-multiply filter blur-3xl opacity-40"></div>

      <div className="container mx-auto px-6 lg:px-12 z-10 relative">
        <h1 className="text-4xl font-bold text-center text-gray-800 mb-8">{t("title")}</h1>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-8 mb-16">
          <div className="bg-white p-6 rounded-xl shadow-sm border border-gray-100">
            <h2 className="text-2xl font-semibold text-gray-800 mb-4 flex items-center">
              <FaRocket className="mr-2 text-blue-600" />
              {t("missionTitle")}
            </h2>
            <p className="text-lg leading-relaxed mb-6">{t("missionBody")}</p>
          </div>

          <div className="bg-white p-6 rounded-xl shadow-sm border border-gray-100">
            <h2 className="text-2xl font-semibold text-gray-800 mb-4 flex items-center">
              <FaBullseye className="mr-2 text-green-600" />
              {t("visionTitle")}
            </h2>
            <p className="text-gray-600 leading-relaxed">{t("visionBody")}</p>
          </div>
        </div>

        <div className="mt-12">
          <h2 className="text-3xl font-semibold text-center text-gray-800 mb-8">{t("teamTitle")}</h2>

          {loading ? (
            <div className="text-center">
              <div className="loader"></div>
              <p className="text-center text-gray-600">{t("loadingTeam")}</p>
            </div>
          ) : (
            <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-8">
              <div className="bg-white p-6 shadow-lg rounded-lg text-center transition-transform transform hover:scale-105">
                <Image src={Shivamurthy} alt="Dr. Shivamurthy R.C" className="w-24 h-24 rounded-full mx-auto mb-4" width={96} height={96} />
                <h3 className="text-xl font-bold text-gray-800 mb-4">Dr. Shivamurthy R.C</h3>
                <p className="text-gray-600 mb-4">{t("guide")}</p>
              </div>
              <div className="bg-white p-6 shadow-lg rounded-lg text-center transition-transform transform hover:scale-105">
                <Image src={Guide} alt="Prof. Akshatha M" className="w-24 h-24 rounded-full mx-auto mb-4" width={96} height={96} />
                <h3 className="text-xl font-bold text-gray-800 mb-4">Prof. Akshatha M</h3>
                <p className="text-gray-600 mb-4">{t("coGuide")}</p>
              </div>

              {githubData.map((member) => (
                <div key={member.githubUrl} className="bg-white p-6 shadow-lg rounded-lg text-center transition-transform transform hover:scale-105">
                  <Image src={member.avatarUrl} alt={member.name} className="w-24 h-24 rounded-full mx-auto mb-4" width={96} height={96} />
                  <div className="font-semibold text-lg text-gray-800 mb-2">{member.name}</div>
                  <p className="text-gray-600 mb-2">{t(`roles.${member.role}`)}</p>
                  <p className="text-gray-600 mb-4">{t("publicRepos", { count: member.publicRepos ?? 0 })}</p>
                  <a
                    href={member.githubUrl}
                    target="_blank"
                    rel="noopener noreferrer"
                    className="mt-4 flex justify-center items-center space-x-2 text-gray-800 hover:text-blue-600"
                  >
                    <FaGithub className="text-2xl" />
                    <span className="text-lg">GitHub</span>
                  </a>
                </div>
              ))}
            </div>
          )}
        </div>

        <div className="mt-12 text-center">
          <h3 className="text-xl font-semibold text-gray-800 mb-4">{t("joinTitle")}</h3>
          <p className="text-gray-600">{t("joinBody")}</p>
        </div>
      </div>
    </section>
  );
}
