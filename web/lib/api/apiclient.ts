export const api = (url: string, payload: Record<string, unknown> = {}) => {
  const request = async (method: "GET" | "POST" | "PUT" | "DELETE") => {
    const options: RequestInit = {
      method,
      headers: {
        "Content-Type": "application/json",
      },
    };

    if (method !== "GET") {
      options.body = JSON.stringify(payload);
    }

    const normalizedUrl = url.startsWith("/") ? url : `/${url}`;
    const response = await fetch(normalizedUrl, options);

    // 401 handling: only redirect on protected pages, never on auth endpoints or public/auth routes
    if (response.status === 401) {
      const isAuthEndpoint = normalizedUrl.startsWith("/api/auth/");
      const path = typeof window !== "undefined" ? window.location.pathname : "";
      const isPublicOrAuthRoute = path === "/" || path === "/login" || path === "/signup";
      if (typeof window !== "undefined" && !isAuthEndpoint && !isPublicOrAuthRoute) {
        window.location.href = "/login";
        return null;
      }
      if (normalizedUrl === "/api/auth/me") {
        return null;
      }
    }

    const contentType = response.headers.get("content-type");
    if (!contentType?.includes("application/json")) {
      if (!response.ok) {
        throw new Error(`HTTP Error: ${response.status} ${response.statusText}`);
      }
      throw new Error("API did not return a valid JSON response");
    }

    const result = await response.json();

    if (result.status === 0 || !response.ok) {
      const err = result?.error;
      const message =
        err?.field?.detail ||
        err?.message ||
        err?.errorMessage ||
        `HTTP Error: ${response.status} ${response.statusText}`;
      throw new Error(message);
    }

    return result;
  };

  return {
    get: () => request("GET"),       
    post: () => request("POST"),     
        put: () => request("PUT"),
    delete: () => request("DELETE"),
  };
};