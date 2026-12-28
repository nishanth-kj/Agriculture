const PUBLIC_PAGES = ["/", "/login", "/signup"];

/**
 * Where an expired session on `pathname` should go, in the same language (`/hi/profile` ->
 * `/hi/login`), or null when the page is public and the visitor should stay on it.
 */
export function loginPathFor(pathname: string, locales: readonly string[]): string | null {
  const [, first = ""] = pathname.split("/");
  const prefix = locales.includes(first) ? `/${first}` : "";
  const page = pathname.slice(prefix.length).replace(/\/+$/, "") || "/";
  return PUBLIC_PAGES.includes(page) ? null : `${prefix}/login`;
}
