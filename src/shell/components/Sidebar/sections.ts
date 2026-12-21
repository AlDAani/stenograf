import { BookOpen, Box, ListVideo, Settings } from "lucide-react";
import type { ComponentType } from "react";

import type { Route } from "../../../lib/nav";

export type Section = "queue" | "library" | "models" | "settings";

export type QueueState = "working" | "paused" | "idle";

export interface SectionEntry {
  id: Section;
  icon: ComponentType<{ size?: number }>;
  route: Route;
}

/** In sidebar order; Cmd/Ctrl + position switches to the section. */
export const SECTIONS: SectionEntry[] = [
  { id: "queue", icon: ListVideo, route: { name: "queue" } },
  { id: "library", icon: BookOpen, route: { name: "library" } },
  { id: "models", icon: Box, route: { name: "models" } },
  { id: "settings", icon: Settings, route: { name: "settings" } },
];

/** A transcript lives in the library. */
export function sectionOf(route: Route): Section {
  return route.name === "transcript" ? "library" : route.name;
}
