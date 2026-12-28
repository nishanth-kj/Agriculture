"use client";

/** Last resort, when the layout itself fails: no translations or styles are available here. */
export default function GlobalError({ reset }: { error: Error & { digest?: string }; reset: () => void }) {
  return (
    <html lang="en">
      <body style={{ fontFamily: "system-ui, sans-serif", textAlign: "center", padding: "20vh 1rem" }}>
        <h1>Something went wrong</h1>
        <button type="button" onClick={reset}>
          Refresh
        </button>
      </body>
    </html>
  );
}
