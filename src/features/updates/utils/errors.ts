export function errorDetail(e: unknown): string | null {
  if (typeof e === "string") return e.trim() || null;
  if (e instanceof Error) return e.message || null;
  if (e && typeof e === "object" && "detail" in e) {
    const detail = (e as { detail: unknown }).detail;
    return typeof detail === "string" ? detail : null;
  }
  return null;
}
