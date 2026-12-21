import type { Settings } from "../../types";

/** Mirrors core::types::Settings::default. */
export function defaultSettings(): Settings {
  return {
    modelId: "gigaam-v4",
    language: "auto",
    uiLanguage: "system",
    outputMode: "libraryOnly",
    outputDir: null,
    autoExport: ["txt"],
    timestampsInText: true,
    removeFillers: false,
    replacements: [],
    skipUnchanged: true,
    autoStart: true,
    autoUpdate: true,
    theme: "system",
  };
}
